const EXPECTED_ERROR: &str = "which is not assignable to custom type";

fn main() {
    let _ = good_ormning::sqlite::good_query!(
        dbm,
        "sqlite_gen_migrate_add_field",
        r#"update "bannna" set "zamzam" = ?1"#;
        &mut db,
        p1: i64 = 7
    );
}
