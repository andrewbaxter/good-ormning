const EXPECTED_ERROR: &str = "which is not assignable to custom type";

fn main() {
    let _ = good_ormning::mariadb::good_query!(
        dbm,
        "mariadb_gen_migrate_add_field",
        r#"update `bannna` set `zamzam` = ?"#;
        &mut db,
        p1: i64 = 7
    );
}
