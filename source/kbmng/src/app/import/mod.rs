use anyhow::anyhow;

use crate::{app, msgln};

pub fn import_bundle(input: String, bundle_name: String) -> anyhow::Result<()> {
    msgln!("importing bundle '{}' from '{}'", bundle_name, input);

    if !std::path::Path::new(&input).exists() {
        anyhow::bail!("input path '{}' does not exist", input);
    }

    if !std::fs::metadata(&input)?.is_file() {
        anyhow::bail!("input path '{}' is not a file", input);
    }

    let bundle_path = format!("{}/{}", app::get_kb_folder_path(), bundle_name);
    std::fs::remove_dir_all(&bundle_path).ok();
    std::fs::create_dir_all(&bundle_path)?;

    msgln!("extract location: '{}'", bundle_path);

    let file = std::fs::File::open(input)?;
    let decompressor = flate2::read::GzDecoder::new(file);
    let mut archive = tar::Archive::new(decompressor);

    for entry in archive.entries()? {
        let mut entry = entry?;

        let path = match entry.path() {
            Ok(p) => p,
            Err(_) => continue,
        };

        let (folder_path, filename) = match path.parent() {
            Some(p) => (
                p,
                match path.file_name() {
                    Some(f) => f,
                    None => {
                        return Err(anyhow!("invalid file path in bundle: '{}'", path.display()));
                    }
                },
            ),
            None => return Err(anyhow!("invalid file path in bundle: '{}'", path.display())),
        };

        msgln!("extracting file '{}'", path.display());

        let output_path = format!("{}/{}", bundle_path, folder_path.display());
        let file_path = format!("{}/{}", output_path, filename.to_string_lossy());
        std::fs::create_dir_all(&output_path)?;

        let output_file = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&file_path)?;

        let mut output_writer = std::io::BufWriter::new(output_file);

        std::io::copy(&mut entry, &mut output_writer)?;
    }

    msgln!("finished importing bundle '{}'", bundle_name);

    Ok(())
}
