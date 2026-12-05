use super::*;

pub(super) fn migrate(conn: &Connection, path: &Path) -> Result<()> {
    create_migration_backup(conn, path, 15)?;
    let tx = conn.unchecked_transaction()?;
    tx.execute_batch(crate::session_collaboration::SCHEMA)?;
    let has_column: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM pragma_table_info('turn_queue') WHERE name = 'session_message_id')",
        [],
        |row| row.get(0),
    )?;
    if !has_column {
        tx.execute_batch("ALTER TABLE turn_queue ADD COLUMN session_message_id TEXT;")?;
    }
    // A v15 file walks the later steps in the same launch (plugin providers
    // then the turn-queue priority block), so this step only stamps its own
    // version.
    tx.pragma_update(None, "user_version", 16)?;
    tx.commit()
        .context("commit session collaboration migration")?;
    Ok(())
}

pub(super) fn initialize_batches(conn: &Connection) -> Result<()> {
    conn.execute_batch(include_str!("../session_collaboration/batches.sql"))?;
    Ok(())
}

pub(super) fn migrate_batches(conn: &Connection, path: &Path) -> Result<()> {
    create_migration_backup(conn, path, 35)?;
    let tx = conn.unchecked_transaction()?;
    // Local.1 also used v35 without the upstream turn/queue columns. Repair
    // that layout inside this migration so the original v35 backup survives.
    if !super::turn_permission_ceiling_migration::is_initialized(&tx)? {
        super::turn_permission_ceiling_migration::backfill(&tx)?;
    }
    initialize_batches(&tx)?;
    // Preserve historical deliveries and queue identities. Never regroup work on upgrade.
    tx.execute_batch(
        "INSERT OR IGNORE INTO completion_batch_members(receipt_id,batch_id)
        SELECT id,id FROM session_collaboration_messages WHERE kind='completion' ORDER BY rowid",
    )?;
    tx.pragma_update(None, "user_version", 36)?;
    tx.commit().context("commit completion batch migration")
}

pub(super) fn migrate_external_write_ceiling(conn: &Connection, path: &Path) -> Result<()> {
    let backup = create_migration_backup(conn, path, 36)?;
    let tx = conn.unchecked_transaction()?;
    let has_column: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM pragma_table_info('session_collaboration_messages') WHERE name='external_write_ceiling')",
        [],
        |row| row.get(0),
    )?;
    if !has_column {
        tx.execute_batch(
            "ALTER TABLE session_collaboration_messages ADD COLUMN external_write_ceiling TEXT;",
        )?;
    }
    tx.pragma_update(None, "user_version", 37i64)?;
    tx.commit().with_context(|| {
        format!(
            "commit schema v36 to v37 migration; backup {} remains",
            backup.display()
        )
    })?;
    Ok(())
}
