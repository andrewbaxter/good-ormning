use {
    chrono::{
        TimeZone,
        Utc,
    },
    good_ormning::good_module,
    integration_tests::MyString,
    pglite_oxide::PgliteServer,
};

async fn db<'a>() -> Result<(tokio_postgres::Client, PgliteServer), loga::Error> {
    let server = PgliteServer::temporary_tcp().map_err(|e| loga::err(e))?;
    let (client, db_conn) =
        tokio_postgres::connect(&server.connection_uri(), tokio_postgres::NoTls).await.map_err(|e| loga::err(e))?;
    tokio::spawn(async move {
        if let Err(e) = db_conn.await {
            eprintln!("connection error: {}", e);
        }
    });
    return Ok((client, server));
}

#[tokio::test]
async fn test_base_insert() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_base_insert");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_base_insert",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bannanana" ("hizat")
           values
             ($1)
           "#;
        &mut db,
        p1: string = "soy"
    ).await?;
    assert_eq!(good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_base_insert",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "bannanana"."hizat" as "hizat"
           from
             "bannanana"
           "#;
        &mut db
    ).await?, "soy");
    Ok(())
}

#[tokio::test]
async fn test_delete() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_delete");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_delete",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "b" ("hizat")
           values
             ('seeon')
           "#;
        &mut db
    ).await?;
    assert_eq!(good_ormning::pg::good_query_opt!(
        dbm,
        "pg_gen_delete",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "b"."hizat" as "hizat"
           from
             "b"
           "#;
        &mut db
    ).await?, Some("seeon".to_string()));
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_delete",
        //# genemichaels-external: sql-formatter-pg
        r#"delete from "b"
           "#;
        &mut db
    ).await?;
    assert_eq!(good_ormning::pg::good_query_opt!(
        dbm,
        "pg_gen_delete",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "b"."hizat" as "hizat"
           from
             "b"
           "#;
        &mut db
    ).await?, None);
    Ok(())
}

#[tokio::test]
async fn test_delete_cte_macro() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_delete_cte");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_delete_cte",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "b" ("hizat")
           values
             ('seeon')
           "#;
        &mut db
    ).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_delete_cte",
        //# genemichaels-external: sql-formatter-pg
        r#"with
             "hibbo" ("zathi") as (
               select
                 "b"."hizat" as "zathi"
               from
                 "b"
             )
           delete from "b"
           where
             exists (
               select
                 "hibbo"."zathi" as "zathi"
               from
                 "hibbo"
               where
                 "hibbo"."zathi" = "b"."hizat"
             )
           "#;
        &mut db
    ).await?;
    assert_eq!(good_ormning::pg::good_query_opt!(
        dbm,
        "pg_gen_delete_cte",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "b"."hizat" as "hizat"
           from
             "b"
           "#;
        &mut db
    ).await?, None);
    Ok(())
}

#[tokio::test]
async fn test_delete_returning() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_delete_returning");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_delete_returning",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "b" ("hizat")
           values
             ('seeon')
           "#;
        &mut db
    ).await?;
    assert!(good_ormning::pg::good_query_opt!(
        dbm,
        "pg_gen_delete_returning",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "b"."hizat" as "hizat"
           from
             "b"
           "#;
        &mut db
    ).await?.is_some());
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_delete_returning",
        //# genemichaels-external: sql-formatter-pg
        r#"delete from "b"
           where
             "b"."hizat" = $1
           "#;
        &mut db,
        p1: string = "seeon"
    ).await?;
    assert!(good_ormning::pg::good_query_opt!(
        dbm,
        "pg_gen_delete_returning",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "b"."hizat" as "hizat"
           from
             "b"
           "#;
        &mut db
    ).await?.is_none());
    Ok(())
}

#[tokio::test]
async fn test_delete_where() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_delete_where");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_delete_where",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "ba" ("hizat")
           values
             ('seeon')
           "#;
        &mut db
    ).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_delete_where",
        //# genemichaels-external: sql-formatter-pg
        r#"delete from "ba"
           where
             "ba"."hizat" = $1
           "#;
        &mut db,
        p1: string = "nozo"
    ).await?;
    assert_eq!(good_ormning::pg::good_query_opt!(
        dbm,
        "pg_gen_delete_where",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "ba"."hizat" as "hizat"
           from
             "ba"
           "#;
        &mut db
    ).await?, Some("seeon".to_string()));
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_delete_where",
        //# genemichaels-external: sql-formatter-pg
        r#"delete from "ba"
           where
             "ba"."hizat" = $1
           "#;
        &mut db,
        p1: string = "seeon"
    ).await?;
    assert_eq!(good_ormning::pg::good_query_opt!(
        dbm,
        "pg_gen_delete_where",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "ba"."hizat" as "hizat"
           from
             "ba"
           "#;
        &mut db
    ).await?, None);
    Ok(())
}

#[tokio::test]
async fn test_good_query_combinations() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_default");
    good_module!(dbm_custom, "pg_gen_base_insert");
    let (db_raw, _cont) = db().await?;
    let mut client = dbm::migrate(db_raw, None).await?;

    // 1. Non-default db
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_default",
        "insert into default_table (id) values (1)";
        &mut client
    ).await?;

    // 2. Non-default db (another one)
    let (db_custom_raw, _cont2) = db().await?;
    let mut client_custom = dbm_custom::migrate(db_custom_raw, None).await?;
    good_ormning::pg::good_query!(
        dbm_custom,
        "pg_gen_base_insert",
        "insert into bannanana (hizat) values ('test')";
        &mut client_custom
    ).await?;

    // 3. Non-default version
    let mut client_v0 = dbm::DbPgGenDefault0(client.0);
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_default",
        0,
        "insert into default_table (id) values (2)";
        &mut client_v0
    ).await?;
    client.0 = client_v0.0;

    // 4. Non-default db and version
    good_ormning::pg::good_query!(
        dbm_custom,
        "pg_gen_base_insert",
        1,
        "insert into bannanana (hizat) values ('test2')";
        &mut client_custom
    ).await?;
    Ok(())
}

#[tokio::test]
async fn test_inline_param_i32() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_inline_param_i32");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_inline_param_i32",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bananna" ("hizat")
           values
             ($1)
           "#;
        &mut db,
        p1: i32 = 22
    ).await?;
    assert_eq!(good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_inline_param_i32",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "bananna"."hizat" as "hizat"
           from
             "bananna"
           where
             "bananna"."hizat" = $1
           "#;
        &mut db,
        p1: i32 = 22
    ).await?, 22);
    Ok(())
}

#[tokio::test]
async fn test_inline_param_i32_common_syntax() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_inline_param_i32_common");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_inline_param_i32_common",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bananna" ("hizat")
           values
             (${i32 = 22})
           "#;
        &mut db
    ).await?;
    assert_eq!(good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_inline_param_i32_common",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "bananna"."hizat" as "hizat"
           from
             "bananna"
           where
             "bananna"."hizat" = ${i32 = 22}
           "#;
        &mut db
    ).await?, 22);
    Ok(())
}

#[tokio::test]
async fn test_insert_on_conflict_do_nothing() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_insert_on_conflict_do_nothing");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    assert!(good_ormning::pg::good_query_opt!(
        dbm,
        "pg_gen_insert_on_conflict_do_nothing",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bannanana" ("hizat")
           values
             ($1)
           on conflict do nothing
           returning
             1 as "one"
           "#;
        &mut db,
        p1: string = "soy"
    ).await?.is_some());
    assert!(good_ormning::pg::good_query_opt!(
        dbm,
        "pg_gen_insert_on_conflict_do_nothing",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bannanana" ("hizat")
           values
             ($1)
           on conflict do nothing
           returning
             1 as "one"
           "#;
        &mut db,
        p1: string = "soy"
    ).await?.is_none());
    Ok(())
}

#[tokio::test]
async fn test_insert_on_conflict_update() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_insert_on_conflict_update");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    assert_eq!(good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_insert_on_conflict_update",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bannanana" ("hizat", "two")
           values
             ($1, $2)
           on conflict ("hizat") do update
           set
             "two" = "bannanana"."two" + 1
           returning
             "bannanana"."two" as "two"
           "#;
        &mut db,
        p1: string = "soy",
        p2: i32 = 33
    ).await?, 33);
    assert_eq!(good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_insert_on_conflict_update",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bannanana" ("hizat", "two")
           values
             ($1, $2)
           on conflict ("hizat") do update
           set
             "two" = "bannanana"."two" + 1
           returning
             "bannanana"."two" as "two"
           "#;
        &mut db,
        p1: string = "soy",
        p2: i32 = 7
    ).await?, 34);
    assert_eq!(good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_insert_on_conflict_update",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bannanana" ("hizat", "two")
           values
             ($1, $2)
           on conflict ("hizat") do update
           set
             "two" = "bannanana"."two" + 1
           returning
             "bannanana"."two" as "two"
           "#;
        &mut db,
        p1: string = "yyyy",
        p2: i32 = 7
    ).await?, 7);
    Ok(())
}

#[tokio::test]
async fn test_migrate_add_field() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_migrate_add_field");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, Some(&|v| Box::pin(async move {
        match v {
            dbm::DbPgGenMigrateAddFieldVersions::V0(db) => {
                good_ormning::pg::good_query!(
                    dbm,
                    "pg_gen_migrate_add_field",
                    0,
                    //# genemichaels-external: sql-formatter-pg
                    r#"insert into
                         "bannna" ("hizat")
                       values
                         ('nizoot')
                       "#;
                    db
                ).await?;
            },
            _ => { },
        }
        return Ok(());
    }))).await?;
    match good_ormning::pg::good_query_opt!(
        dbm,
        "pg_gen_migrate_add_field",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "bannna"."hizat" as "hizat",
             "bannna"."zomzom" as "zomzom",
             "bannna"."zamzam" as "zamzam",
             "bannna"."zemzem" as "zemzem"
           from
             "bannna"
           "#;
        &mut db
    ).await? {
        Some(x) => {
            assert_eq!(x.zomzom, true);
            assert_eq!(x.zamzam, integration_tests::MyI64(7));
            assert_eq!(x.zemzem, integration_tests::MyI64(5));
            assert_eq!(&x.hizat, "nizoot");
        },
        None => assert!(false),
    };
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_migrate_add_field",
        //# genemichaels-external: sql-formatter-pg
        r#"update
             "bannna"
           set
             "zamzam" = -9,
             "zemzem" = (4)
           "#;
        &mut db
    ).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_migrate_add_field",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bannna" ("hizat", "zomzom", "zamzam", "zemzem")
           values
             ('b', false, -1, 2)
           "#;
        &mut db
    ).await?;
    let rows = good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_migrate_add_field",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "bannna"."hizat" as "hizat",
             "bannna"."zamzam" as "zamzam",
             "bannna"."zemzem" as "zemzem"
           from
             "bannna"
           order by
             "bannna"."hizat"
           "#;
        &mut db
    ).await?.into_iter().map(|r| (r.hizat, r.zamzam, r.zemzem)).collect::<Vec<_>>();
    assert_eq!(
        rows,
        vec![
            ("b".to_string(), integration_tests::MyI64(-1), integration_tests::MyI64(2)),
            ("nizoot".to_string(), integration_tests::MyI64(-9), integration_tests::MyI64(4))
        ]
    );
    Ok(())
}

#[tokio::test]
async fn test_migrate_constraints() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_migrate_constraints");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, Some(&|v| Box::pin(async move {
        match v {
            dbm::DbPgGenMigrateConstraintsVersions::V0(db) => {
                good_ormning::pg::good_query!(
                    dbm,
                    "pg_gen_migrate_constraints",
                    0,
                    //# genemichaels-external: sql-formatter-pg
                    r#"insert into
                         "bananna" ("hizat", "zomzom")
                       values
                         ('a', 1)
                       "#;
                    db
                ).await?;
                good_ormning::pg::good_query!(
                    dbm,
                    "pg_gen_migrate_constraints",
                    0,
                    //# genemichaels-external: sql-formatter-pg
                    r#"insert into
                         "peel" ("bananna_hizat", "bananna_zomzom")
                       values
                         ('a', 1)
                       "#;
                    db
                ).await?;
            },
            dbm::DbPgGenMigrateConstraintsVersions::V2(db) => {
                good_ormning::pg::good_query!(
                    dbm,
                    "pg_gen_migrate_constraints",
                    2,
                    //# genemichaels-external: sql-formatter-pg
                    r#"insert into
                         "peel" ("bananna_hizat", "bananna_zomzom")
                       values
                         ('a', 1)
                       "#;
                    db
                ).await?;
            },
            _ => { },
        }
        return Ok(());
    }))).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_migrate_constraints",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "banana" ("zomzom")
           values
             (2)
           "#;
        &mut db
    ).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_migrate_constraints",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "peel" ("bananna_zomzom")
           values
             (2)
           "#;
        &mut db
    ).await?;

    // Foreign key is enforced
    assert!(good_ormning::pg::good_query!(
        dbm,
        "pg_gen_migrate_constraints",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "peel" ("bananna_zomzom")
           values
             (3)
           "#;
        &mut db
    ).await.is_err());
    Ok(())
}

#[tokio::test]
async fn test_migrate_indices() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_migrate_indices");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_migrate_indices",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "banana" ("hizat2")
           values
             ('a')
           "#;
        &mut db
    ).await?;

    // Index is unique
    assert!(good_ormning::pg::good_query!(
        dbm,
        "pg_gen_migrate_indices",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "banana" ("hizat2")
           values
             ('a')
           "#;
        &mut db
    ).await.is_err());
    Ok(())
}

#[tokio::test]
async fn test_migrate_add_table() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_migrate_add_table");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_migrate_add_table",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "migrate_add_table_two" ("two")
           values
             ($1)
           "#;
        &mut db,
        p1: i32 = 23
    ).await?;
    Ok(())
}

#[tokio::test]
async fn test_migrate_make_field_optional() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_migrate_make_field_optional");
    let (db, _cont) = db().await?;
    let _db = dbm::migrate(db, None).await?;
    Ok(())
}

#[tokio::test]
async fn test_migrate_pre_migration() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_migrate_pre_migration");
    let (db, _cont) = db().await?;
    let _db = dbm::migrate(db, Some(&|v| Box::pin(async move {
        match v {
            dbm::DbPgGenMigratePreMigrationVersions::V0(db) => {
                good_ormning::pg::good_query!(
                    dbm,
                    "pg_gen_migrate_pre_migration",
                    0,
                    //# genemichaels-external: sql-formatter-pg
                    r#"insert into
                         "migrate_pre_migration_v0_two" ("two")
                       values
                         (7)
                       "#;
                    db
                ).await?;
            },
            _ => { },
        }
        return Ok(());
    }))).await?;
    Ok(())
}

#[tokio::test]
async fn test_migrate_remove_field() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_migrate_remove_field");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_migrate_remove_field",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bnanaa" ("hizat")
           values
             ($1)
           "#;
        &mut db,
        p1: string = "yordol"
    ).await?;
    Ok(())
}

#[tokio::test]
async fn test_migrate_remove_table() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_migrate_remove_table");
    let (db, _cont) = db().await?;
    let _db = dbm::migrate(db, None).await?;
    Ok(())
}

#[tokio::test]
async fn test_migrate_rename_field() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_migrate_rename_field");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_migrate_rename_field",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bannna" ("hizat")
           values
             ('nizoot')
           "#;
        &mut db
    ).await?;
    Ok(())
}

#[tokio::test]
async fn test_migrate_rename_table() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_migrate_rename_table");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, Some(&|v| Box::pin(async move {
        match v {
            dbm::DbPgGenMigrateRenameTableVersions::V0(db) => {
                good_ormning::pg::good_query!(
                    dbm,
                    "pg_gen_migrate_rename_table",
                    0,
                    //# genemichaels-external: sql-formatter-pg
                    r#"insert into
                         "migrate_rename_table_bnanana" ("hizat")
                       values
                         ('survives')
                       "#;
                    db
                ).await?;
            },
            _ => { },
        }
        return Ok(());
    }))).await?;
    assert_eq!(good_ormning::pg::good_query_opt!(
        dbm,
        "pg_gen_migrate_rename_table",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "bana"."hizat" as "hizat"
           from
             "bana"
           "#;
        &mut db
    ).await?, Some("survives".to_string()));
    Ok(())
}

#[tokio::test]
async fn test_nested_paren() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_nested_paren");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;

    // Insert: (val=1, a=false, b=true), (val=2, a=true, b=false), (val=3, a=false,
    // b=false) Query: WHERE val > 1 AND (a OR b) Correct parens: only val=2 matches
    // (2>1 AND (true OR false)) Without parens: (val > 1 AND a) OR b => val=1 also
    // matches via b=true
    for (val, a, b) in [(1i32, false, true), (2i32, true, false), (3i32, false, false)] {
        good_ormning::pg::good_query!(
            dbm,
            "pg_gen_nested_paren",
            //# genemichaels-external: sql-formatter-pg
            r#"insert into
                 "t" ("val", "a", "b")
               values
                 ($1, $2, $3)
               "#;
            &mut db,
            p1: i32 = val,
            p2: bool = a,
            p3: bool = b
        ).await?;
    }
    let rows = good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_nested_paren",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "t"."val" as "val"
           from
             "t"
           where
             "t"."val" > $1
             and (
               "t"."a"
               or "t"."b"
             )
           "#;
        &mut db,
        p1: i32 = 1
    ).await?;
    assert_eq!(rows, vec![2i32]);
    Ok(())
}

#[tokio::test]
async fn test_param_custom() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_param_custom");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    let x_0 = integration_tests::MyBool(true);
    let x_1 = integration_tests::MyI32(13);
    let x_2 = integration_tests::MyI64(-22);
    let x_3 = integration_tests::MyU32(14);
    let x_4 = integration_tests::MyF32(12.);
    let x_5 = integration_tests::MyF64(99.);
    let x_6 = integration_tests::MyBytes("hi".as_bytes().to_vec());
    let x_7 = integration_tests::MyString("hogo".to_string());
    let x_8 = integration_tests::MyUtctimeChrono(Utc.with_ymd_and_hms(1999, 11, 14, 1, 2, 13).unwrap());
    let x_9 = integration_tests::MyUtctimeChrono(Utc.with_ymd_and_hms(1999, 6, 14, 10, 13, 57).unwrap());
    let x_10 =
        integration_tests::MyUtctimeJiff(
            jiff::civil::DateTime::new(1999, 11, 14, 1, 2, 13, 0)
                .unwrap()
                .to_zoned(jiff::tz::TimeZone::UTC)
                .unwrap()
                .timestamp(),
        );
    let x_11 =
        integration_tests::MyUtctimeJiff(
            jiff::civil::DateTime::new(1999, 6, 14, 10, 13, 57, 0)
                .unwrap()
                .to_zoned(jiff::tz::TimeZone::UTC)
                .unwrap()
                .timestamp(),
        );
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_param_custom",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bananna" (
               "x_0",
               "x_1",
               "x_2",
               "x_3",
               "x_4",
               "x_5",
               "x_6",
               "x_7",
               "x_8",
               "x_9",
               "x_10",
               "x_11"
             )
           values
             ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
           "#;
        &mut db,
        p1: MyBool = & x_0,
        p2: MyI32 = & x_1,
        p3: MyI64 = & x_2,
        p4: MyU32 = & x_3,
        p5: MyF32 = & x_4,
        p6: MyF64 = & x_5,
        p7: MyBytes = & x_6,
        p8: MyString = & x_7,
        p9: MyUtctimeChrono = & x_8,
        p10: MyUtctimeChrono = & x_9,
        p11: MyUtctimeJiff = & x_10,
        p12: MyUtctimeJiff = & x_11
    ).await?;
    let res = good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_param_custom",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "bananna"."x_0" as "x_0",
             "bananna"."x_1" as "x_1",
             "bananna"."x_2" as "x_2",
             "bananna"."x_3" as "x_3",
             "bananna"."x_4" as "x_4",
             "bananna"."x_5" as "x_5",
             "bananna"."x_6" as "x_6",
             "bananna"."x_7" as "x_7",
             "bananna"."x_8" as "x_8",
             "bananna"."x_9" as "x_9",
             "bananna"."x_10" as "x_10",
             "bananna"."x_11" as "x_11"
           from
             "bananna"
           "#;
        &mut db
    ).await?;
    assert_eq!(x_0, res.x_0);
    assert_eq!(x_1, res.x_1);
    assert_eq!(x_2, res.x_2);
    assert_eq!(x_3, res.x_3);
    assert_eq!(x_4, res.x_4);
    assert_eq!(x_5, res.x_5);
    assert_eq!(x_6, res.x_6);
    assert_eq!(x_7, res.x_7);
    assert_eq!(x_8, res.x_8);
    assert_eq!(x_9, res.x_9);
    assert_eq!(x_10, res.x_10);
    assert_eq!(x_11, res.x_11);
    Ok(())
}

#[tokio::test]
async fn test_param_i32() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_param_i32");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_param_i32",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bananna" ("hizat")
           values
             ($1)
           "#;
        &mut db,
        p1: i32 = 22
    ).await?;
    assert_eq!(good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_param_i32",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "bananna"."hizat" as "hizat"
           from
             "bananna"
           "#;
        &mut db
    ).await?, 22);
    Ok(())
}

#[tokio::test]
async fn test_param_opt_custom() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_param_opt_custom");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_param_opt_custom",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bananna" ("hizat")
           values
             ($1)
           "#;
        &mut db,
        p1: opt MyString = Some(&MyString("higgins".into()))
    ).await?;
    assert_eq!(good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_param_opt_custom",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "bananna"."hizat" as "hizat"
           from
             "bananna"
           "#;
        &mut db
    ).await?, Some(MyString("higgins".into())));
    Ok(())
}

#[tokio::test]
async fn test_param_opt_i32() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_param_opt_i32");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_param_opt_i32",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bananna" ("hizat")
           values
             ($1)
           "#;
        &mut db,
        p1: opt i32 = Some(47)
    ).await?;
    assert_eq!(good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_param_opt_i32",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "bananna"."hizat" as "hizat"
           from
             "bananna"
           "#;
        &mut db
    ).await?, Some(47));
    Ok(())
}

#[tokio::test]
async fn test_param_opt_i32_null() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_param_opt_i32_null");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_param_opt_i32_null",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bananna" ("hizat")
           values
             (null)
           "#;
        &mut db
    ).await?;
    assert_eq!(good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_param_opt_i32_null",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "bananna"."hizat" as "hizat"
           from
             "bananna"
           "#;
        &mut db
    ).await?, None);
    Ok(())
}

#[tokio::test]
async fn test_param_utctime_chrono() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_param_utctime_chrono");
    let (db, _cont) = db().await?;
    let ref_date = chrono::TimeZone::with_ymd_and_hms(&chrono::Utc, 1937, 12, 1, 0, 0, 0).unwrap();
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_param_utctime_chrono",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bananna" ("hizat")
           values
             ($1)
           "#;
        &mut db,
        p1: utctime_s_chrono = ref_date
    ).await?;
    assert_eq!(good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_param_utctime_chrono",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "bananna"."hizat" as "hizat"
           from
             "bananna"
           "#;
        &mut db
    ).await?, ref_date);
    Ok(())
}

#[tokio::test]
async fn test_query_between() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_base_insert");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_base_insert",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bannanana" ("hizat", "hizat2")
           values
             ('a', 5)
           "#;
        &mut db
    ).await?;
    let res = good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_base_insert",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             count(*) as "x"
           from
             "bannanana"
           where
             "hizat2" between 1 and 10
           "#;
        &mut db
    ).await?;
    assert_eq!(res, 1i64);
    Ok(())
}

#[tokio::test]
async fn test_query_case() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_base_insert");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_base_insert",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bannanana" ("hizat", "hizat2")
           values
             ('a', 5)
           "#;
        &mut db
    ).await?;
    let res = good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_base_insert",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             case
               when "hizat2" > 0 then 'positive'
               else 'non-positive'
             end as "res"
           from
             "bannanana"
           "#;
        &mut db
    ).await?;
    assert_eq!(res, "positive");
    Ok(())
}

#[tokio::test]
async fn test_query_collate() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_query_collate");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_query_collate",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bananna" ("hizat")
           values
             ('abc')
           "#;
        &mut db
    ).await?;
    let res = good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_query_collate",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "hizat" as "x"
           from
             "bananna"
           where
             "hizat" collate "C" = 'abc'
           "#;
        &mut db
    ).await?;
    assert_eq!(res, "abc");
    Ok(())
}

#[tokio::test]
async fn test_query_concat() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_query_concat");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_query_concat",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bananna" ("hizat")
           values
             ($1)
           "#;
        &mut db,
        p1: string = "hello"
    ).await?;
    assert_eq!(good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_query_concat",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "bananna"."hizat" || ' world' as "out"
           from
             "bananna"
           "#;
        &mut db
    ).await?, "hello world");
    Ok(())
}

#[tokio::test]
async fn test_query_correlated_subquery() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_query_correlated_subquery");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_query_correlated_subquery",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "b" ("hizat")
           values
             ('seeon')
           "#;
        &mut db
    ).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_query_correlated_subquery",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "snap" ("hizat")
           values
             ('seeon')
           "#;
        &mut db
    ).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_query_correlated_subquery",
        //# genemichaels-external: sql-formatter-pg
        r#"delete from "b"
           where
             exists (
               select
                 1
               from
                 "snap"
               where
                 "b"."hizat" = "snap"."hizat"
             )
           "#;
        &mut db
    ).await?;
    assert_eq!(good_ormning::pg::good_query_opt!(
        dbm,
        "pg_gen_query_correlated_subquery",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "b"."hizat" as "hizat"
           from
             "b"
           "#;
        &mut db
    ).await?, None);
    Ok(())
}

#[tokio::test]
async fn test_query_cte_subquery() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_query_cte_subquery");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_query_cte_subquery",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bananna" ("hizat")
           values
             ('a')
           "#;
        &mut db
    ).await?;
    let res = good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_query_cte_subquery",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             (
               with
                 "t" as (
                   select
                     1 as "v"
                 )
               select
                 "v"
               from
                 "t"
             ) as "x"
           "#;
        &mut db
    ).await?;
    assert_eq!(res, Some(1i32));
    Ok(())
}

#[tokio::test]
async fn test_query_filter() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_query_filter");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_query_filter",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bananna" ("hizat", "two")
           values
             ($1, $2)
           "#;
        &mut db,
        p1: string = "a",
        p2: i32 = 10
    ).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_query_filter",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bananna" ("hizat", "two")
           values
             ($1, $2)
           "#;
        &mut db,
        p1: string = "b",
        p2: i32 = 20
    ).await?;
    let res = good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_query_filter",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             sum("two") filter (
               where
                 "hizat" = 'a'
             ) as "x"
           from
             "bananna"
           "#;
        &mut db
    ).await?;
    assert_eq!(res, Some(10i64));
    Ok(())
}

#[tokio::test]
async fn test_query_having() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_query_having");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_query_having",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bananna" ("hizat", "two")
           values
             ('a', 10)
           "#;
        &mut db
    ).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_query_having",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bananna" ("hizat", "two")
           values
             ('b', 20)
           "#;
        &mut db
    ).await?;
    let res = good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_query_having",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "hizat" as "x"
           from
             "bananna"
           group by
             "hizat"
           having
             sum("two") > 15
           "#;
        &mut db
    ).await?;
    assert_eq!(res, vec!["b".to_string()]);
    Ok(())
}

#[tokio::test]
async fn test_query_is_distinct_from() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_query_is_distinct_from");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_query_is_distinct_from",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bananna" ("hizat")
           values
             (null)
           "#;
        &mut db
    ).await?;
    let res = good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_query_is_distinct_from",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             count(*) as "x"
           from
             "bananna"
           where
             "hizat" is distinct from 'abc'
           "#;
        &mut db
    ).await?;
    assert_eq!(res, 1i64);
    let res2 = good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_query_is_distinct_from",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             count(*) as "x"
           from
             "bananna"
           where
             "hizat" is not distinct from null
           "#;
        &mut db
    ).await?;
    assert_eq!(res2, 1i64);
    Ok(())
}

#[tokio::test]
async fn test_query_is_null() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_query_is_null");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_query_is_null",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bananna" ("hizat")
           values
             ($1)
           "#;
        &mut db,
        p1: string = "not null"
    ).await?;
    assert_eq!(good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_query_is_null",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             count(*) as "count"
           from
             "bananna"
           where
             "bananna"."hizat" is not null
           "#;
        &mut db
    ).await?, 1i64);
    Ok(())
}

#[tokio::test]
async fn test_query_like() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_query_like");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_query_like",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bananna" ("hizat")
           values
             ($1)
           "#;
        &mut db,
        p1: string = "apple pie"
    ).await?;
    assert_eq!(good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_query_like",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "bananna"."hizat" as "hizat"
           from
             "bananna"
           where
             "bananna"."hizat" like $1
           "#;
        &mut db,
        p1: string = "apple%"
    ).await?, "apple pie");
    Ok(())
}

#[tokio::test]
async fn test_query_like_escape() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_query_like_escape");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_query_like_escape",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bananna" ("hizat")
           values
             ('a%b')
           "#;
        &mut db
    ).await?;
    let res = good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_query_like_escape",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             count(*) as "x"
           from
             "bananna"
           where
             "hizat" like 'a!%b' escape '!'
           "#;
        &mut db
    ).await?;
    assert_eq!(res, 1i64);
    Ok(())
}

#[tokio::test]
async fn test_query_row_number() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_query_row_number");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_query_row_number",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bananna" ("hizat")
           values
             ($1)
           "#;
        &mut db,
        p1: string = "a"
    ).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_query_row_number",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bananna" ("hizat")
           values
             ($1)
           "#;
        &mut db,
        p1: string = "b"
    ).await?;
    let res = good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_query_row_number",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "bananna"."hizat" as "hizat",
             row_number() over (
               order by
                 "bananna"."hizat" asc
             ) as "row_num"
           from
             "bananna"
           "#;
        &mut db
    ).await?;
    assert_eq!(res.len(), 2);
    assert_eq!(res[0].hizat, "a");
    assert_eq!(res[0].row_num, 1i64);
    assert_eq!(res[1].hizat, "b");
    assert_eq!(res[1].row_num, 2i64);
    Ok(())
}

#[tokio::test]
async fn test_query_tuple_cmp() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_base_insert");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    db
        .0
        .execute("insert into bannanana (hizat, hizat2) values ('a', 1), ('b', 2), ('c', 3)", &[])
        .await
        .map_err(loga::err)?;
    let res = good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_base_insert",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             hizat
           from
             bannanana
           where
             (hizat, hizat2) < ('b', 3)
           order by
             hizat
           "#;
        &mut db
    ).await?;
    assert_eq!(res.len(), 2);
    assert_eq!(res[0], "a");
    assert_eq!(res[1], "b");
    let res2 = good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_base_insert",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             hizat
           from
             bannanana
           where
             (hizat, hizat2) = ('b', 2)
           "#;
        &mut db
    ).await?;
    assert_eq!(res2.len(), 1);
    assert_eq!(res2[0], "b");
    Ok(())
}

#[tokio::test]
async fn test_query_tuple_in() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_base_insert");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    db
        .0
        .execute("insert into bannanana (hizat, hizat2) values ('a', 1), ('b', 2), ('c', 3)", &[])
        .await
        .map_err(loga::err)?;
    let res = good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_base_insert",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             hizat
           from
             bannanana
           where
             (hizat, hizat2) in (('a', 1), ('c', 3))
           order by
             hizat
           "#;
        &mut db
    ).await?;
    assert_eq!(res.len(), 2);
    assert_eq!(res[0], "a");
    assert_eq!(res[1], "c");
    Ok(())
}

#[tokio::test]
async fn test_query_union() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_base_insert");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_base_insert",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "hizat" as "hizat"
           from
             "bannanana"
           union
           select
             "hizat" as "hizat"
           from
             "bannanana"
           "#;
        &mut db
    ).await?;
    Ok(())
}

#[tokio::test]
async fn test_query_window_frame() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_query_window_frame");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    for i in 1 ..= 3 {
        good_ormning::pg::good_query!(
            dbm,
            "pg_gen_query_window_frame",
            //# genemichaels-external: sql-formatter-pg
            r#"insert into
                 "bananna" ("hizat", "two")
               values
                 ('key', $1)
               "#;
            &mut db,
            p1: i32 = i
        ).await?;
    }
    let res = good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_query_window_frame",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             sum("two") over (
               order by
                 "two" rows between unbounded preceding
                 and current row
             ) as "x"
           from
             "bananna"
           "#;
        &mut db
    ).await?;
    assert_eq!(res, vec![Some(1i64), Some(3i64), Some(6i64)]);
    Ok(())
}

#[tokio::test]
async fn test_repeated_param() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_repeated_param");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_repeated_param",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "genrerank" (
               "date",
               "genre",
               "secondary",
               "sort",
               "rank",
               "track"
             )
           values
             ($1, $2, $3, $4, $5, $6)
           on conflict ("genre", "secondary", "sort", "track") do update
           set
             "date" = $1,
             "rank" = $5
           "#;
        &mut db,
        p1: i32 = 20260501,
        p2: string = "rock",
        p3: string = "classic",
        p4: i32 = 1,
        p5: i32 = 10,
        p6: string = "song1"
    ).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_repeated_param",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "genrerank" (
               "date",
               "genre",
               "secondary",
               "sort",
               "rank",
               "track"
             )
           values
             ($1, $2, $3, $4, $5, $6)
           on conflict ("genre", "secondary", "sort", "track") do update
           set
             "date" = $1,
             "rank" = $5
           "#;
        &mut db,
        p1: i32 = 20260502,
        p2: string = "rock",
        p3: string = "classic",
        p4: i32 = 1,
        p5: i32 = 5,
        p6: string = "song1"
    ).await?;
    assert_eq!(good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_repeated_param",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "genrerank"."date" as "date"
           from
             "genrerank"
           "#;
        &mut db
    ).await?, 20260502);
    assert_eq!(good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_repeated_param",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "genrerank"."rank" as "rank"
           from
             "genrerank"
           "#;
        &mut db
    ).await?, 5);
    Ok(())
}

#[tokio::test]
async fn test_returning_wildcard() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_base_insert");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    let res = good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_base_insert",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bannanana" ("hizat")
           values
             ('hi')
           returning
             *
           "#;
        &mut db
    ).await?;
    assert_eq!(res.hizat, "hi");
    Ok(())
}

#[tokio::test]
async fn test_select_cte() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_select_cte");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_select_cte",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "select_cte_bannanana" ("hizat", "hizat2")
           values
             ($1, $2)
           "#;
        &mut db,
        p1: i32 = 1,
        p2: i32 = 7
    ).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_select_cte",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "select_cte_bannanana" ("hizat", "hizat2")
           values
             ($1, $2)
           "#;
        &mut db,
        p1: i32 = 1,
        p2: i32 = 99
    ).await?;
    let mut res = good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_select_cte",
        //# genemichaels-external: sql-formatter-pg
        r#"with
             "hibbo" ("zathi") as (
               select
                 "select_cte_bannanana"."hizat2" as "hizat2"
               from
                 "select_cte_bannanana"
             )
           select
             "hibbo"."zathi" as "zathi"
           from
             "hibbo"
           "#;
        &mut db
    ).await?;
    res.sort();
    assert_eq!(res, vec![7, 99]);
    Ok(())
}

#[tokio::test]
async fn test_select_group_by() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_select_group_by");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_select_group_by",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bannanana" ("hizat", "hizat2")
           values
             ($1, $2)
           "#;
        &mut db,
        p1: i32 = 1,
        p2: i32 = 7
    ).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_select_group_by",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bannanana" ("hizat", "hizat2")
           values
             ($1, $2)
           "#;
        &mut db,
        p1: i32 = 1,
        p2: i32 = 99
    ).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_select_group_by",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bannanana" ("hizat", "hizat2")
           values
             ($1, $2)
           "#;
        &mut db,
        p1: i32 = 2,
        p2: i32 = 3
    ).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_select_group_by",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bannanana" ("hizat", "hizat2")
           values
             ($1, $2)
           "#;
        &mut db,
        p1: i32 = 2,
        p2: i32 = 10
    ).await?;
    let mut res = good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_select_group_by",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             sum("bannanana"."hizat2") as "hizat2"
           from
             "bannanana"
           group by
             "bannanana"."hizat"
           "#;
        &mut db
    ).await?;
    res.sort();
    assert_eq!(res, vec![Some(13i64), Some(106i64)]);
    Ok(())
}

#[tokio::test]
async fn test_select_join() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_select_join");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, Some(&|v| Box::pin(async move {
        match v {
            dbm::DbPgGenSelectJoinVersions::V1(db) => {
                good_ormning::pg::good_query!(
                    dbm,
                    "pg_gen_select_join",
                    //# genemichaels-external: sql-formatter-pg
                    r#"insert into
                         "b" ("hizat", "three")
                       values
                         ('key', 33)
                       "#;
                    db
                ).await?;
                good_ormning::pg::good_query!(
                    dbm,
                    "pg_gen_select_join",
                    //# genemichaels-external: sql-formatter-pg
                    r#"insert into
                         "select_join_two" ("hizat", "two")
                       values
                         ('key', 'no')
                       "#;
                    db
                ).await?;
            },
        }
        return Ok(());
    }))).await?;
    let res = good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_select_join",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "b"."three" as "three",
             "select_join_two"."two" as "two"
           from
             "b"
             left join "select_join_two" on ("b"."hizat"::text) = "select_join_two"."hizat"
           "#;
        &mut db
    ).await?;
    assert_eq!(res.three, 33);
    assert_eq!(res.two, Some("no".into()));
    Ok(())
}

#[tokio::test]
async fn test_select_join_cross() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_select_join");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, Some(&|v| Box::pin(async move {
        match v {
            dbm::DbPgGenSelectJoinVersions::V1(db) => {
                good_ormning::pg::good_query!(
                    dbm,
                    "pg_gen_select_join",
                    //# genemichaels-external: sql-formatter-pg
                    r#"insert into
                         "b" ("hizat", "three")
                       values
                         ('a', 1)
                       "#;
                    db
                ).await?;
                good_ormning::pg::good_query!(
                    dbm,
                    "pg_gen_select_join",
                    //# genemichaels-external: sql-formatter-pg
                    r#"insert into
                         "b" ("hizat", "three")
                       values
                         ('b', 2)
                       "#;
                    db
                ).await?;
                good_ormning::pg::good_query!(
                    dbm,
                    "pg_gen_select_join",
                    //# genemichaels-external: sql-formatter-pg
                    r#"insert into
                         "select_join_two" ("hizat", "two")
                       values
                         ('x', 'y')
                       "#;
                    db
                ).await?;
                good_ormning::pg::good_query!(
                    dbm,
                    "pg_gen_select_join",
                    //# genemichaels-external: sql-formatter-pg
                    r#"insert into
                         "select_join_two" ("hizat", "two")
                       values
                         ('z', 'w')
                       "#;
                    db
                ).await?;
            },
        }
        return Ok(());
    }))).await?;
    let res = good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_select_join",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "b"."three" as "three",
             "select_join_two"."two" as "two"
           from
             "b"
             cross join "select_join_two"
           "#;
        &mut db
    ).await?;
    assert_eq!(res.len(), 4);
    Ok(())
}

#[tokio::test]
async fn test_select_join_full() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_select_join");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, Some(&|v| Box::pin(async move {
        match v {
            dbm::DbPgGenSelectJoinVersions::V1(db) => {
                good_ormning::pg::good_query!(
                    dbm,
                    "pg_gen_select_join",
                    //# genemichaels-external: sql-formatter-pg
                    r#"insert into
                         "b" ("hizat", "three")
                       values
                         ('key', 33)
                       "#;
                    db
                ).await?;
                good_ormning::pg::good_query!(
                    dbm,
                    "pg_gen_select_join",
                    //# genemichaels-external: sql-formatter-pg
                    r#"insert into
                         "b" ("hizat", "three")
                       values
                         ('lonely', 44)
                       "#;
                    db
                ).await?;
                good_ormning::pg::good_query!(
                    dbm,
                    "pg_gen_select_join",
                    //# genemichaels-external: sql-formatter-pg
                    r#"insert into
                         "select_join_two" ("hizat", "two")
                       values
                         ('key', 'yes')
                       "#;
                    db
                ).await?;
                good_ormning::pg::good_query!(
                    dbm,
                    "pg_gen_select_join",
                    //# genemichaels-external: sql-formatter-pg
                    r#"insert into
                         "select_join_two" ("hizat", "two")
                       values
                         ('orphan', 'no')
                       "#;
                    db
                ).await?;
            },
        }
        return Ok(());
    }))).await?;
    let res = good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_select_join",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "b"."three" as "three",
             "select_join_two"."two" as "two"
           from
             "b"
             full outer join "select_join_two" on ("b"."hizat"::text) = "select_join_two"."hizat"
           "#;
        &mut db
    ).await?;
    assert_eq!(res.len(), 3);
    Ok(())
}

#[tokio::test]
async fn test_select_join_inner() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_select_join");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, Some(&|v| Box::pin(async move {
        match v {
            dbm::DbPgGenSelectJoinVersions::V1(db) => {
                good_ormning::pg::good_query!(
                    dbm,
                    "pg_gen_select_join",
                    //# genemichaels-external: sql-formatter-pg
                    r#"insert into
                         "b" ("hizat", "three")
                       values
                         ('key', 33)
                       "#;
                    db
                ).await?;
                good_ormning::pg::good_query!(
                    dbm,
                    "pg_gen_select_join",
                    //# genemichaels-external: sql-formatter-pg
                    r#"insert into
                         "b" ("hizat", "three")
                       values
                         ('nomatch', 44)
                       "#;
                    db
                ).await?;
                good_ormning::pg::good_query!(
                    dbm,
                    "pg_gen_select_join",
                    //# genemichaels-external: sql-formatter-pg
                    r#"insert into
                         "select_join_two" ("hizat", "two")
                       values
                         ('key', 'yes')
                       "#;
                    db
                ).await?;
            },
        }
        return Ok(());
    }))).await?;
    let res = good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_select_join",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "b"."three" as "three",
             "select_join_two"."two" as "two"
           from
             "b"
             inner join "select_join_two" on ("b"."hizat"::text) = "select_join_two"."hizat"
           "#;
        &mut db
    ).await?;
    assert_eq!(res.len(), 1);
    assert_eq!(res[0].three, 33);
    assert_eq!(res[0].two, "yes".to_string());
    Ok(())
}

#[tokio::test]
async fn test_select_join_right() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_select_join");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, Some(&|v| Box::pin(async move {
        match v {
            dbm::DbPgGenSelectJoinVersions::V1(db) => {
                good_ormning::pg::good_query!(
                    dbm,
                    "pg_gen_select_join",
                    //# genemichaels-external: sql-formatter-pg
                    r#"insert into
                         "b" ("hizat", "three")
                       values
                         ('key', 33)
                       "#;
                    db
                ).await?;
                good_ormning::pg::good_query!(
                    dbm,
                    "pg_gen_select_join",
                    //# genemichaels-external: sql-formatter-pg
                    r#"insert into
                         "select_join_two" ("hizat", "two")
                       values
                         ('key', 'yes')
                       "#;
                    db
                ).await?;
                good_ormning::pg::good_query!(
                    dbm,
                    "pg_gen_select_join",
                    //# genemichaels-external: sql-formatter-pg
                    r#"insert into
                         "select_join_two" ("hizat", "two")
                       values
                         ('nomatch', 'orphan')
                       "#;
                    db
                ).await?;
            },
        }
        return Ok(());
    }))).await?;
    let res = good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_select_join",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "b"."three" as "three",
             "select_join_two"."two" as "two"
           from
             "b"
             right join "select_join_two" on ("b"."hizat"::text) = "select_join_two"."hizat"
           "#;
        &mut db
    ).await?;
    assert_eq!(res.len(), 2);
    Ok(())
}

#[tokio::test]
async fn test_select_limit() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_select_limit");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_select_limit",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bannanana" ("hizat")
           values
             ($1)
           "#;
        &mut db,
        p1: string = "soy"
    ).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_select_limit",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bannanana" ("hizat")
           values
             ($1)
           "#;
        &mut db,
        p1: string = "soy"
    ).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_select_limit",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bannanana" ("hizat")
           values
             ($1)
           "#;
        &mut db,
        p1: string = "soy"
    ).await?;
    assert_eq!(good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_select_limit",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "bannanana"."hizat" as "hizat"
           from
             "bannanana"
           limit
             2
           "#;
        &mut db
    ).await?.len(), 2);
    Ok(())
}

#[tokio::test]
async fn test_select_offset() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_select_offset");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    for v in [0, 1, 2, 3, 4] {
        good_ormning::pg::good_query!(
            dbm,
            "pg_gen_select_offset",
            //# genemichaels-external: sql-formatter-pg
            r#"insert into
                 "bannanana" ("hizat")
               values
                 ($1)
               "#;
            &mut db,
            p1: i32 = v
        ).await?;
    }

    // Parameterized offset skips the first `p1` rows.
    assert_eq!(good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_select_offset",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "bannanana"."hizat" as "hizat"
           from
             "bannanana"
           order by
             "bannanana"."hizat" asc
           limit
             2
           offset
             $1
           "#;
        &mut db,
        p1: i64 = 2
    ).await?, vec![2, 3]);

    // A different offset value yields a different window.
    assert_eq!(good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_select_offset",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "bannanana"."hizat" as "hizat"
           from
             "bannanana"
           order by
             "bannanana"."hizat" asc
           limit
             2
           offset
             $1
           "#;
        &mut db,
        p1: i64 = 4
    ).await?, vec![4]);
    Ok(())
}

#[tokio::test]
async fn test_select_order() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_select_order");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_select_order",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bannanana" ("hizat")
           values
             ($1)
           "#;
        &mut db,
        p1: i32 = 0
    ).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_select_order",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bannanana" ("hizat")
           values
             ($1)
           "#;
        &mut db,
        p1: i32 = 12
    ).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_select_order",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bannanana" ("hizat")
           values
             ($1)
           "#;
        &mut db,
        p1: i32 = 9
    ).await?;
    assert_eq!(good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_select_order",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "bannanana"."hizat" as "hizat"
           from
             "bannanana"
           order by
             "bannanana"."hizat" asc
           "#;
        &mut db
    ).await?, vec![0, 9, 12]);
    Ok(())
}

#[tokio::test]
async fn test_select_window() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_select_window");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_select_window",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "select_window_bannanana" ("hizat", "hizat2")
           values
             ($1, $2)
           "#;
        &mut db,
        p1: i32 = 1,
        p2: i32 = 7
    ).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_select_window",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "select_window_bannanana" ("hizat", "hizat2")
           values
             ($1, $2)
           "#;
        &mut db,
        p1: i32 = 1,
        p2: i32 = 99
    ).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_select_window",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "select_window_bannanana" ("hizat", "hizat2")
           values
             ($1, $2)
           "#;
        &mut db,
        p1: i32 = 2,
        p2: i32 = 3
    ).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_select_window",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "select_window_bannanana" ("hizat", "hizat2")
           values
             ($1, $2)
           "#;
        &mut db,
        p1: i32 = 2,
        p2: i32 = 10
    ).await?;
    let mut res = good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_select_window",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             sum("select_window_bannanana"."hizat2") over (
               partition by
                 "select_window_bannanana"."hizat"
             ) as "hizat2"
           from
             "select_window_bannanana"
           "#;
        &mut db
    ).await?.into_iter().collect::<Vec<_>>();
    res.sort();
    assert_eq!(res, vec![Some(13i64), Some(13i64), Some(106i64), Some(106i64)]);
    Ok(())
}

#[tokio::test]
async fn test_set_ops_all() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_set_ops_all");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_set_ops_all",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "b" ("hizat")
           values
             ('a')
           "#;
        &mut db
    ).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_set_ops_all",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "b" ("hizat")
           values
             ('a')
           "#;
        &mut db
    ).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_set_ops_all",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "b" ("hizat")
           values
             ('b')
           "#;
        &mut db
    ).await?;

    // INTERSECT ALL
    let res = good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_set_ops_all",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             'a' as "h"
           intersect all
           select
             "b"."hizat" as "h"
           from
             "b"
           "#;
        &mut db
    ).await?;
    assert_eq!(res.len(), 1);

    // EXCEPT ALL
    let res = good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_set_ops_all",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "b"."hizat" as "h"
           from
             "b"
           except all
           select
             'a' as "h"
           "#;
        &mut db
    ).await?;
    assert_eq!(res.len(), 2);
    Ok(())
}

#[tokio::test]
async fn test_update() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_update");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_update",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "bananna" ("hizat")
           values
             ('yog')
           "#;
        &mut db
    ).await?;
    assert_eq!(good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_update",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "bananna"."hizat" as "hizat"
           from
             "bananna"
           "#;
        &mut db
    ).await?, "yog");
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_update",
        //# genemichaels-external: sql-formatter-pg
        r#"update "bananna"
           set
             "hizat" = 'tep'
           "#;
        &mut db
    ).await?;
    assert_eq!(good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_update",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "bananna"."hizat" as "hizat"
           from
             "bananna"
           "#;
        &mut db
    ).await?, "tep");
    Ok(())
}

#[tokio::test]
async fn test_update_returning() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_update_returning");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_update_returning",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "b" ("hizat")
           values
             ('yog')
           "#;
        &mut db
    ).await?;
    assert_eq!(good_ormning::pg::good_query_opt!(
        dbm,
        "pg_gen_update_returning",
        //# genemichaels-external: sql-formatter-pg
        r#"update "b"
           set
             "hizat" = 'tep'
           returning
             "b"."hizat" as "hizat"
           "#;
        &mut db
    ).await?, Some("tep".to_string()));
    Ok(())
}

#[tokio::test]
async fn test_update_where() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_update_where");
    let (db, _cont) = db().await?;
    let mut db = dbm::migrate(db, None).await?;
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_update_where",
        //# genemichaels-external: sql-formatter-pg
        r#"insert into
             "ban" ("hizat")
           values
             ('yog')
           "#;
        &mut db
    ).await?;
    assert_eq!(good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_update_where",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "ban"."hizat" as "hizat"
           from
             "ban"
           "#;
        &mut db
    ).await?, "yog");
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_update_where",
        //# genemichaels-external: sql-formatter-pg
        r#"update "ban"
           set
             "hizat" = $1
           where
             "ban"."hizat" = $2
           "#;
        &mut db,
        p1: string = "tep",
        p2: string = "yog2"
    ).await?;
    assert_eq!(good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_update_where",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "ban"."hizat" as "hizat"
           from
             "ban"
           "#;
        &mut db
    ).await?, "yog");
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_update_where",
        //# genemichaels-external: sql-formatter-pg
        r#"update "ban"
           set
             "hizat" = $1
           where
             "ban"."hizat" = $2
           "#;
        &mut db,
        p1: string = "tep",
        p2: string = "yog"
    ).await?;
    assert_eq!(good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_update_where",
        //# genemichaels-external: sql-formatter-pg
        r#"select
             "ban"."hizat" as "hizat"
           from
             "ban"
           "#;
        &mut db
    ).await?, "tep");
    Ok(())
}

#[tokio::test]
async fn test_fixes_pg() -> Result<(), loga::Error> {
    good_module!(dbm, "pg_gen_fixes");
    let (mut client, _cont) = db().await?;

    // Migrate with a borrowed client
    let mut db = dbm::migrate(&mut client, None).await?;

    // Multi-row insert, serial column not required, float literal, u32
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_fixes",
        r#"insert into "t" ("name", "n", "f", "u") values ('a', 1, 1.5, 4000000000), ('b', 2, 2.5, 1), ('c', 2, 3.5, 2)"#;
        &mut db
    ).await?;
    assert_eq!(good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_fixes",
        r#"select "t"."name" from "t" where "t"."n" >= $2 and "t"."n" <= $1 order by "t"."name""#;
        &mut db,
        p1: i32 = 1,
        p2: i32 = 0
    ).await?, vec!["a".to_string()]);
    assert_eq!(good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_fixes",
        r#"select "t"."name" from "t" where "t"."n" = $2 and "t"."name" <> $1 order by "t"."name""#;
        &mut db,
        p1: string = "b",
        p2: i32 = 2
    ).await?, vec!["c".to_string()]);

    // On conflict with target does nothing
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_fixes",
        r#"insert into "t" ("name", "n", "f", "u") values ('a', 9, 9.5, $1) on conflict ("name") do nothing"#;
        &mut db,
        p1: u32 = 7
    ).await?;
    assert_eq!(good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_fixes",
        r#"select count("t"."id") as "c" from "t""#;
        &mut db
    ).await?, 3);
    assert_eq!(good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_fixes",
        r#"select "t"."u" from "t" where "t"."name" = 'a'"#;
        &mut db
    ).await?, 4000000000u32);

    // Inline param with braces in the value
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_fixes",
        r#"insert into "u" ("uname", "t_id") values (${string = &format!("{}", "x")}, ${opt i64 = Some(1)})"#;
        &mut db
    ).await?;

    // count distinct
    assert_eq!(good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_fixes",
        r#"select count(distinct "t"."n") as "c" from "t""#;
        &mut db
    ).await?, 2);

    // Scalar subquery is optional
    assert_eq!(good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_fixes",
        r#"select (select "t"."name" from "t" where "t"."n" = 99) as "x""#;
        &mut db
    ).await?, None);

    // Union with order by output name and limit applying to the whole
    assert_eq!(good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_fixes",
        r#"select "t"."name" as "h" from "t" union select "u"."uname" as "h" from "u" order by "h" desc limit 2"#;
        &mut db
    ).await?, vec!["x".to_string(), "c".to_string()]);

    // Select * with join expands all tables
    let rows = good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_fixes",
        r#"select * from "t" inner join "u" on "u"."t_id" = "t"."id""#;
        &mut db
    ).await?;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].name, "a");
    assert_eq!(rows[0].uname, "x");
    assert_eq!(rows[0].t_id, Some(1));

    // In with an array param
    assert_eq!(good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_fixes",
        r#"select "t"."name" from "t" where "t"."n" in ($1) order by "t"."name""#;
        &mut db,
        p1: arr i32 = vec ![2, 3]
    ).await?, vec!["b".to_string(), "c".to_string()]);
    assert_eq!(good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_fixes",
        r#"select "t"."name" from "t" where "t"."name" = any($1) order by "t"."name""#;
        &mut db,
        p1: arr string = vec !["a", "c"]
    ).await?, vec!["a".to_string(), "c".to_string()]);

    // Self join with aliases, derived table alias
    assert_eq!(good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_fixes",
        r#"select "a"."name" as "an" from "t" as "a" inner join "t" as "b" on "a"."n" = "b"."n" and "a"."id" <> "b"."id""#;
        &mut db
    ).await?.len(), 2);
    assert_eq!(good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_fixes",
        r#"select "s"."name" as "nm" from (select "t"."name" from "t") as "s" order by "nm""#;
        &mut db
    ).await?.len(), 3);

    // Recursive CTE, CTE column names from fields
    assert_eq!(good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_fixes",
        r#"with recursive "c" ("n") as (select 1 union all select "c"."n" + 1 from "c" where "c"."n" < 3) select "c"."n" from "c""#;
        &mut db
    ).await?, vec![1, 2, 3]);
    assert_eq!(good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_fixes",
        r#"with "c" as (select "t"."name" from "t") select "c"."name" from "c" order by "c"."name""#;
        &mut db
    ).await?.len(), 3);

    // Functions, cast, float comparisons, int literal with float field
    assert_eq!(
        good_ormning::pg::good_query_many!(
            dbm,
            "pg_gen_fixes",
            r#"select coalesce("t"."x", 0) as "v", cast("t"."n" as text) as "s", upper("t"."name") as "up", length("t"."name") as "l", abs("t"."f" * 2) as "a" from "t" where "t"."f" > 1.5 and "t"."f" < 10 order by "t"."name""#;
            &mut db
        ).await?.into_iter().map(|r| (r.v, r.s, r.up, r.l, r.a)).collect::<Vec<_>>(),
        vec![
            (0i64, "2".to_string(), "B".to_string(), 1i32, 5.0f64),
            (0i64, "2".to_string(), "C".to_string(), 1i32, 7.0f64),
        ]
    );

    // Excluded in on conflict do update
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_fixes",
        r#"insert into "t" ("name", "n", "f", "u") values ('a', 5, 5.5, 5) on conflict ("name") do update set "n" = "excluded"."n""#;
        &mut db
    ).await?;
    assert_eq!(good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_fixes",
        r#"select "t"."n" from "t" where "t"."name" = 'a'"#;
        &mut db
    ).await?, 5);

    // Distinct on
    assert_eq!(good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_fixes",
        r#"select distinct on ("t"."n") "t"."name" from "t" order by "t"."n", "t"."name""#;
        &mut db
    ).await?, vec!["b".to_string(), "a".to_string()]);

    // Implicit cross join, join using
    assert_eq!(good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_fixes",
        r#"select "t"."name" from "t", "u" where "u"."t_id" = "t"."id""#;
        &mut db
    ).await?.len(), 1);
    assert_eq!(good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_fixes",
        r#"select "a"."name" as "an" from "t" as "a" inner join "t" as "b" using ("n") where "a"."id" <> "b"."id""#;
        &mut db
    ).await?.len(), 2);

    // Update from with alias, delete using with alias
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_fixes",
        r#"update "t" as "a" set "n" = 7 from "u" where "u"."t_id" = "a"."id""#;
        &mut db
    ).await?;
    assert_eq!(good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_fixes",
        r#"select "t"."n" from "t" where "t"."name" = 'a'"#;
        &mut db
    ).await?, 7);
    good_ormning::pg::good_query!(
        dbm,
        "pg_gen_fixes",
        r#"delete from "u" as "x" using "t" where "t"."id" = "x"."t_id" and "t"."n" = 7"#;
        &mut db
    ).await?;

    // More functions, now() as a timestamp
    let r = good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_fixes",
        r#"select substr("t"."name", 1, 1) as "s", floor("t"."f") as "r", concat("t"."name", '!') as "c", now() as "t" from "t" where "t"."name" = 'a'"#;
        &mut db
    ).await?;
    assert_eq!((r.s, r.r, r.c), ("a".to_string(), 1.0, "a!".to_string()));
    assert!(r.t > Utc.with_ymd_and_hms(2020, 1, 1, 0, 0, 0).unwrap());
    assert_eq!(good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_fixes",
        r#"select string_agg("t"."name", ',') as "g" from "t" where "t"."name" = 'a'"#;
        &mut db
    ).await?, Some("a".to_string()));
    assert_eq!(good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_fixes",
        r#"select "t"."name" from "t" order by nullif("t"."n", 2) asc nulls first, "t"."name""#;
        &mut db
    ).await?, vec!["b".to_string(), "c".to_string(), "a".to_string()]);
    assert_eq!(good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_fixes",
        r#"select "t"."name" from "t" order by nullif("t"."n", 2) desc nulls last, "t"."name""#;
        &mut db
    ).await?, vec!["a".to_string(), "b".to_string(), "c".to_string()]);
    assert_eq!(good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_fixes",
        r#"select string_agg("t"."name", ',' order by nullif("t"."n", 2) nulls first, "t"."name" desc) as "g" from "t""#;
        &mut db
    ).await?, Some("c,b,a".to_string()));
    assert_eq!(
        good_ormning::pg::good_query_many!(
            dbm,
            "pg_gen_fixes",
            r#"select "x"."name", "l"."c" from "t" as "x", lateral (select count(*) as "c" from "t" as "y" where "y"."n" = "x"."n") as "l" order by "x"."name""#;
            &mut db
        ).await?.into_iter().map(|r| (r.name, r.c)).collect::<Vec<_>>(),
        vec![("a".to_string(), 1), ("b".to_string(), 2), ("c".to_string(), 2)]
    );
    assert_eq!(good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_fixes",
        r#"select "x"."name", "g"."i" from "t" as "x" cross join generate_series(1, "x"."n") as "g"("i") where "x"."name" = 'b' order by "g"."i""#;
        &mut db
    ).await?.into_iter().map(|r| (r.name, r.i)).collect::<Vec<_>>(), vec![("b".to_string(), 1), ("b".to_string(), 2)]);
    assert_eq!(good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_fixes",
        r#"select "u"."v", "u"."i" from unnest(array['x', 'y']) with ordinality as "u"("v", "i") order by "u"."i""#;
        &mut db
    ).await?.into_iter().map(|r| (r.v, r.i)).collect::<Vec<_>>(), vec![("x".to_string(), 1), ("y".to_string(), 2)]);
    assert_eq!(good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_fixes",
        r#"select "g"."g", "g"."ordinality" from generate_series(5, 6) with ordinality as "g" order by "g"."g""#;
        &mut db
    ).await?.into_iter().map(|r| (r.g, r.ordinality)).collect::<Vec<_>>(), vec![(5, 1), (6, 2)]);
    assert_eq!(good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_fixes",
        r#"select "t"."name" from "t" where "t"."name" in (select array_to_string(array['a', 'x'], '') as "s") or "t"."name" = array_to_string(array['b'], '') order by "t"."name""#;
        &mut db
    ).await?, vec!["b".to_string()]);
    assert_eq!(good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_fixes",
        r#"select "t"."name" from "t" where "t"."n" = any(array[2, 9]) order by "t"."name""#;
        &mut db
    ).await?, vec!["b".to_string(), "c".to_string()]);
    let r = good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_fixes",
        r#"select '{"a": 1}' is json object as "a", '[1]' is json object as "b", 'x' is not json as "c", '{"a": 1, "a": 2}' is json with unique keys as "d", "t"."name" is json scalar as "e" from "t" where "t"."name" = 'a'"#;
        &mut db
    ).await?;
    assert_eq!((r.a, r.b, r.c, r.d, r.e), (true, false, true, false, false));
    assert_eq!(good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_fixes",
        r#"select string_agg("t"."name", ',' order by "t"."name" desc) as "g" from "t""#;
        &mut db
    ).await?, Some("c,b,a".to_string()));
    assert_eq!(good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_fixes",
        r#"select "t"."name" from "t" order by "t"."name" offset 1 rows fetch first 1 rows only"#;
        &mut db
    ).await?, vec!["b".to_string()]);
    let mut names = good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_fixes",
        r#"select "t"."name" from "t" order by "t"."n" fetch first 1 rows with ties"#;
        &mut db
    ).await?;
    names.sort();
    assert_eq!(names, vec!["b".to_string(), "c".to_string()]);
    assert_eq!(good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_fixes",
        r#"select "t"."name" from "t" where "t"."name" = 'a' for update"#;
        &mut db
    ).await?, vec!["a".to_string()]);
    assert_eq!(good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_fixes",
        r#"select "x"."name" from "t" as "x" where "x"."name" = 'a' for share of "x" skip locked"#;
        &mut db
    ).await?, vec!["a".to_string()]);
    assert_eq!(good_ormning::pg::good_query_many!(
        dbm,
        "pg_gen_fixes",
        r#"select "t"."name" from "t" where "t"."name" = 'a' for update of "t" nowait"#;
        &mut db
    ).await?, vec!["a".to_string()]);

    // One with multiple results is an error
    assert!(good_ormning::pg::good_query_one!(
        dbm,
        "pg_gen_fixes",
        r#"select "t"."name" from "t""#;
        &mut db
    ).await.is_err());
    Ok(())
}
