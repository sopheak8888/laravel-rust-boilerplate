use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table
                .foreign_id("role_id")
                .nullable()
                .constrained()
                .restrict_on_delete();
        })
        .await
}
