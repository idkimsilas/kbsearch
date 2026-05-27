use sea_orm_migration::prelude::*;
use sea_query::{ColumnDef, ForeignKey, ForeignKeyAction, Index, Table};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Create document table
        manager
            .create_table(
                Table::create()
                    .table(Document::Table)
                    .col(
                        ColumnDef::new(Document::Id)
                            .integer()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Document::Filepath).string())
                    .col(ColumnDef::new(Document::LineNumber).big_integer())
                    .col(ColumnDef::new(Document::LineContent).string())
                    .to_owned(),
            )
            .await?;

        // Create term table
        manager
            .create_table(
                Table::create()
                    .table(Term::Table)
                    .col(
                        ColumnDef::new(Term::Id)
                            .integer()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Term::TermText).string().unique_key())
                    .to_owned(),
            )
            .await?;

        // Create document_term junction table
        manager
            .create_table(
                Table::create()
                    .table(DocumentTerm::Table)
                    .col(
                        ColumnDef::new(DocumentTerm::Id)
                            .integer()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(DocumentTerm::DocumentId).big_integer())
                    .col(ColumnDef::new(DocumentTerm::TermId).big_integer())
                    .col(ColumnDef::new(DocumentTerm::Frequency).big_integer())
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_document_term_document")
                            .from(DocumentTerm::Table, DocumentTerm::DocumentId)
                            .to(Document::Table, Document::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_document_term_term")
                            .from(DocumentTerm::Table, DocumentTerm::TermId)
                            .to(Term::Table, Term::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        // Create document_stats table
        manager
            .create_table(
                Table::create()
                    .table(DocumentStats::Table)
                    .col(
                        ColumnDef::new(DocumentStats::DocumentId)
                            .big_integer()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(DocumentStats::TotalTerms).big_integer())
                    .col(ColumnDef::new(DocumentStats::UniqueTerms).big_integer())
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_document_stats_document")
                            .from(DocumentStats::Table, DocumentStats::DocumentId)
                            .to(Document::Table, Document::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        // Create indexes for better search performance
        manager
            .create_index(
                Index::create()
                    .name("idx_document_term_document_id")
                    .col(DocumentTerm::DocumentId)
                    .table(DocumentTerm::Table)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_document_term_term_id")
                    .col(DocumentTerm::TermId)
                    .table(DocumentTerm::Table)
                    .to_owned(),
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(DocumentStats::Table).to_owned())
            .await?;

        manager
            .drop_table(Table::drop().table(DocumentTerm::Table).to_owned())
            .await?;

        manager
            .drop_table(Table::drop().table(Term::Table).to_owned())
            .await?;

        manager
            .drop_table(Table::drop().table(Document::Table).to_owned())
            .await?;

        Ok(())
    }
}

#[derive(DeriveIden)]
enum Document {
    Table,
    Id,
    Filepath,
    LineNumber,
    LineContent,
}

#[allow(clippy::enum_variant_names)]
#[derive(DeriveIden)]
enum Term {
    Table,
    Id,
    TermText,
}

#[derive(DeriveIden)]
enum DocumentTerm {
    Table,
    Id,
    DocumentId,
    TermId,
    Frequency,
}

#[derive(DeriveIden)]
enum DocumentStats {
    Table,
    DocumentId,
    TotalTerms,
    UniqueTerms,
}
