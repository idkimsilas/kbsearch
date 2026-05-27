use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "term")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    #[sea_orm(unique)]
    pub term_text: String,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::document_term::Entity")]
    DocumentTerms,
}

impl Related<super::document_term::Entity> for Entity {
    fn to() -> RelationDef {
        super::document_term::Relation::Term.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
