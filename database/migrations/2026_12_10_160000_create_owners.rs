use laravel::db::Transaction;
pub async fn migrate(tx:&mut Transaction<'_>)->laravel::Result<()>{
 tx.schema().create("owners",|table|{
  table.id(); table.foreign_id("organization_id").constrained().restrict_on_delete();
  table.string("owner_type").length(16); table.string("first_name").nullable(); table.string("last_name").nullable(); table.string("company_name").nullable();
  table.string("tax_id").length(64).nullable(); table.string("email").nullable(); table.string("phone").length(40).nullable();
  table.string("address").nullable(); table.string("postal_code").length(20).nullable(); table.string("city").nullable(); table.string("province").nullable(); table.string("country").nullable();
  table.string("preferred_language").length(10).default("es"); table.string("status").length(16); table.text("notes").nullable(); table.timestamps();
  table.unique(["organization_id","tax_id"]); table.index(["organization_id","status","owner_type"]);
  table.check("owners_type_check",laravel::db::col("owner_type").is_in(["individual","company"]));
  table.check("owners_status_check",laravel::db::col("status").is_in(["active","inactive","archived"]));
  table.check("owners_identity_check", laravel::db::raw!("(owner_type = 'individual' AND first_name IS NOT NULL AND last_name IS NOT NULL) OR (owner_type = 'company' AND company_name IS NOT NULL)"));
 }).await
}
