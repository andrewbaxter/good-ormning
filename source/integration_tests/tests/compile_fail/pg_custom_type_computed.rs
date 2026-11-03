const EXPECTED_ERROR: &str = "which is not assignable to custom type";

fn main() {
    let _ = good_ormning::pg::good_query!(
        dbm,
        "pg_gen_migrate_add_field",
        r#"update "bannna" set "zamzam" = 7 + 1"#;
        &mut db
    );
}
