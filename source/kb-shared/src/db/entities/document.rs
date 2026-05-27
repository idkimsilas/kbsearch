use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "document")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub filepath: String,
    pub line_number: i64,
    pub line_content: String,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::document_term::Entity")]
    DocumentTerms,
    #[sea_orm(has_one = "super::document_stats::Entity")]
    DocumentStats,
}

impl Related<super::document_term::Entity> for Entity {
    fn to() -> RelationDef {
        super::document_term::Relation::Document.def()
    }
}

impl Related<super::document_stats::Entity> for Entity {
    fn to() -> RelationDef {
        super::document_stats::Relation::Document.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
