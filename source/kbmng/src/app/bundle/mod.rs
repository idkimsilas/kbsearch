use anyhow::anyhow;
use futures::future::BoxFuture;
use pdf_oxide::{PdfDocument, converters::ConversionOptions};
use sea_orm::{ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, Set, NotSet};
use std::collections::HashMap;
use std::io::{BufRead, Write};

use crate::{constants, msgln, warnln};
use kb_shared::db::entities::{document, document_stats, document_term, term};
use sea_orm_migration::MigratorTrait;

async fn file_indexing(
    filename: &str,
    dest: &str,
    db: &DatabaseConnection,
) -> anyhow::Result<()> {
    let file = std::fs::OpenOptions::new()
        .read(true)
        .open(filename)
        .map_err(|e| anyhow::anyhow!("failed to open file '{}'; {}", filename, e))?;
    let reader = std::io::BufReader::new(file);
    let mut line_number = 0;

    for line in reader.lines() {
        line_number += 1;

        let line = line?;

        // Tokenize the line (tokenize_text already calls normalize_line internally)
        let terms = kb_shared::search::tokenize_text(&line);

        if terms.is_empty() {
            continue;
        }

        // Count term frequencies for THIS LINE ONLY
        let mut term_frequencies: HashMap<String, i64> = HashMap::new();
        for term_text in &terms {
            *term_frequencies.entry(term_text.clone()).or_insert(0) += 1;
        }

        let total_terms = terms.len() as i64;
        let unique_terms = term_frequencies.len() as i64;

        // Insert document
        let doc = document::ActiveModel {
            id: NotSet,
            filepath: Set(dest.to_string()),
            line_number: Set(line_number),
            line_content: Set(line.clone()),
        };
        let inserted_doc = doc.insert(db).await?;
        let doc_id = inserted_doc.id;

        // Insert terms and document_term relationships
        for (term_text, frequency) in &term_frequencies {
            // Check if term exists, if not create it
            let term_entity = term::Entity::find()
                .filter(term::Column::TermText.eq(term_text))
                .one(db)
                .await?;

            let term_id = if let Some(t) = term_entity {
                t.id
            } else {
                // Create new term with auto-increment
                let new_term = term::ActiveModel {
                    id: NotSet,
                    term_text: Set(term_text.clone()),
                };
                let inserted = new_term.insert(db).await?;
                inserted.id
            };

            // Insert document_term relationship
            let doc_term = document_term::ActiveModel {
                id: NotSet,
                document_id: Set(doc_id),
                term_id: Set(term_id),
                frequency: Set(*frequency),
            };
            doc_term.insert(db).await?;
        }

        // Insert document statistics for BM25 scoring
        let doc_stats = document_stats::ActiveModel {
            document_id: Set(doc_id),
            total_terms: Set(total_terms),
            unique_terms: Set(unique_terms),
        };
        doc_stats.insert(db).await?;

        term_frequencies.clear();
    }

    Ok(())
}

async fn bundle_file(
    filename: String,
    dest: String,
    db: &DatabaseConnection,
    archive: &mut tar::Builder<flate2::write::GzEncoder<std::fs::File>>,
) -> anyhow::Result<()> {
    if !std::path::Path::new(&filename).exists() {
        anyhow::bail!("file not found '{}'", filename);
    }

    let file_len = std::fs::metadata(&filename)?.len();

    if file_len == 0 {
        msgln!("empty file, '{}', nothing to bundle", filename);
        return Ok(());
    }

    // Index the file into the database
    file_indexing(&filename, &dest, db).await?;

    let file = std::fs::OpenOptions::new()
        .read(true)
        .open(&filename)
        .map_err(|e| anyhow::anyhow!("failed to open file '{}'; {}", filename, e))?;
    let reader = std::io::BufReader::new(file);

    let mut header = tar::Header::new_ustar();
    header.set_path(format!("data/{}", dest))?;
    header.set_size(file_len);
    header.set_mode(0o644);
    header.set_cksum();

    archive.append(&header, reader)?;

    Ok(())
}

fn prepare_pdf(pdf_filename: &str, markdown_filename: &str) -> anyhow::Result<()> {
    let markdown_file = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(markdown_filename)
        .map_err(|e| {
            anyhow!(
                "failed to create markdown file '{}': {}",
                markdown_filename,
                e
            )
        })?;
    let mut markdown_writer = std::io::BufWriter::new(markdown_file);

    let options = ConversionOptions {
        embed_images: false,
        include_images: false,
        ..ConversionOptions::default()
    };

    let mut doc = PdfDocument::open(pdf_filename)?;
    let pages_count = doc.page_count()?;

    for page_number in 0..pages_count {
        let content = doc.to_markdown(page_number, &options)?;

        markdown_writer.write_all(content.as_bytes())?;
    }

    Ok(())
}

fn bundle_files_worker<'a>(
    path: String,
    dest: String,
    db: &'a DatabaseConnection,
    archive: &'a mut tar::Builder<flate2::write::GzEncoder<std::fs::File>>,
) -> BoxFuture<'a, anyhow::Result<()>> {
    Box::pin(async move {
        for file in std::fs::read_dir(&path)? {
            let file = file?;
            let file_path = file.path();

            let Some(file_path_str) = file_path.to_str().map(|v| v.to_owned()) else {
                msgln!(
                    "skipping file with non-UTF-8 path '{}'",
                    file_path.to_string_lossy()
                );
                continue;
            };

            if std::fs::metadata(&file_path_str)?.is_dir() {
                let dst = if dest.is_empty() {
                    format!("{}/", file.file_name().to_string_lossy())
                } else {
                    format!("{}/{}/", dest, file.file_name().to_string_lossy())
                };

                // Recursive call
                bundle_files_worker(file_path_str, dst, db, archive).await?;

                continue;
            }

            let archive_filename = format!("{}{}", dest, file.file_name().to_string_lossy());

            // extension check ...
            if let Some((_, extension)) = archive_filename.rsplit_once('.') {
                let extension = extension.to_lowercase();
                if extension != "pdf"
                    && !constants::ALLOWED_FILE_EXTENSIONS.contains(&extension.as_str())
                {
                    msgln!(
                        "skipping file '{}' with unsupported extension",
                        file_path_str
                    );
                    continue;
                }
            } else {
                msgln!("skipping file '{}' with no extension", file_path_str);
                continue;
            }

            msgln!("bundling file '{}'", file_path_str);

            if file_path_str.to_lowercase().ends_with(".pdf") {
                let converted_file = kb_shared::cache::file();
                warnln!("converting PDF to markdown for file '{}'", file_path_str);

                prepare_pdf(&file_path_str, &converted_file)?;

                bundle_file(
                    converted_file,
                    format!("{}.md", archive_filename),
                    db,
                    archive,
                )
                .await?;
            } else {
                bundle_file(file_path_str, archive_filename, db, archive).await?;
            }
        }

        Ok(())
    })
}

async fn prepare_database() -> anyhow::Result<(String, DatabaseConnection)> {
    let db_filename = kb_shared::cache::file();
    let db_path = format!("{}.db", db_filename);

    // Delete old database if exists
    if std::path::Path::new(&db_path).exists() {
        std::fs::remove_file(&db_path)?;
    }

    std::fs::File::create(&db_path)
        .map_err(|e| anyhow!("failed to create database file '{}': {}", db_path, e))?;

    let db = kb_shared::db::connect_database(&db_path).await?;
    kb_shared::db::Migrator::up(&db, None).await?;

    Ok((db_path, db))
}

fn archive_database(
    archive: &mut tar::Builder<flate2::write::GzEncoder<std::fs::File>>,
    db_path: String,
) -> anyhow::Result<()> {
    let file_len = std::fs::metadata(&db_path)?.len();
    let file = std::fs::OpenOptions::new()
        .read(true)
        .open(&db_path)
        .map_err(|e| anyhow!("failed to open database file '{}': {}", db_path, e))?;
    let reader = std::io::BufReader::new(file);

    let mut header = tar::Header::new_ustar();
    header.set_path("index.db")?;
    header.set_size(file_len);
    header.set_mode(0o644);
    header.set_cksum();
    archive.append(&header, reader)?;

    Ok(())
}

fn archive_metadata(
    archive: &mut tar::Builder<flate2::write::GzEncoder<std::fs::File>>,
    desc: Option<String>,
) -> anyhow::Result<String> {
    let metadata = serde_yaml::to_string(&kb_shared::bundle::BundleMetadata {
        owner: whoami::username().unwrap_or_default(),
        desc: desc.unwrap_or_default(),
    })?;

    let mut header = tar::Header::new_ustar();
    header.set_path("metadata.yaml")?;
    header.set_size(metadata.len() as u64);
    header.set_mode(0o644);
    header.set_cksum();
    archive.append(&header, metadata.as_bytes())?;

    Ok(metadata)
}

fn initialize_archive(
    path: String,
    compression: u32,
) -> anyhow::Result<tar::Builder<flate2::write::GzEncoder<std::fs::File>>> {
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&path)
        .map_err(|e| anyhow!("failed to create file {}: {}", path, e))?;

    let gzip = flate2::write::GzEncoder::new(file, flate2::Compression::new(compression));
    let archiver = tar::Builder::new(gzip);

    Ok(archiver)
}

pub async fn bundle(
    compression: u32,
    desc: Option<String>,
    input: String,
    output: String,
) -> anyhow::Result<()> {
    msgln!(
        "Bundling folder '{}' into '{}' with compression level {}",
        input,
        output,
        compression
    );

    if !std::path::Path::new(&input).exists() {
        anyhow::bail!("input path '{}' does not exist", input);
    }

    if !std::fs::metadata(&input)?.is_dir() {
        anyhow::bail!("input path '{}' is not a directory", input);
    }

    msgln!("preparing the database...");

    let (db_path, db) = prepare_database().await?;

    msgln!("preparing the bundle file...");

    let mut archive = initialize_archive(output, compression)?;

    msgln!("starting to bundle");

    bundle_files_worker(input, String::new(), &db, &mut archive).await?;
    archive_metadata(&mut archive, desc)?;
    archive_database(&mut archive, db_path)?;

    msgln!("finished bundling");

    Ok(())
}
