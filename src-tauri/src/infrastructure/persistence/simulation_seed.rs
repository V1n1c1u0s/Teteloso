use jiff::{tz::TimeZone, Timestamp};
use rusqlite::{params, Connection};

use crate::domain::time::{add_days, add_hours, format_utc_rfc3339, local_date_from_utc};

/// Seeds only an explicitly selected disposable test profile. IDs are stable so reruns are idempotent.
pub fn seed_simulation_data(connection: &mut Connection, now: Timestamp) -> rusqlite::Result<()> {
    let transaction = connection.transaction()?;
    let categories = ["Trabalho", "Estudo", "Pessoal", "Saúde", "Casa", "Finanças"];
    let examples = [
        (
            "Implementar autenticação no sistema",
            "Adicionar autenticação e revisar o fluxo de acesso.",
        ),
        (
            "Estudar algoritmos de busca",
            "Revisar busca binária e árvores.",
        ),
        (
            "Finalizar relatório do projeto",
            "Incluir gráficos e análises.",
        ),
        (
            "Configurar backup automático",
            "Validar retenção e recuperação dos arquivos.",
        ),
        ("Ler sobre containers", "Estudar Docker e OCI."),
        ("Planejar TCC", "Definir tema, escopo e objetivos."),
    ];
    let mut history_fixtures = Vec::new();

    for index in 0..42_i64 {
        let category = categories[index as usize % categories.len()];
        let (title, description) = if let Some(example) = examples.get(index as usize) {
            (example.0.to_owned(), Some(example.1.to_owned()))
        } else {
            (
                format!("Atividade de rotina {:02}", index + 1),
                Some(format!(
                    "Item sintético para teste de navegação e persistência #{:02}.",
                    index + 1
                )),
            )
        };
        let (progress, stored_status, history_status, due_at) = match index {
            0..=11 => (
                100,
                "completed",
                "completed",
                Some(add_days(now, -((index % 5) + 1))),
            ),
            12..=25 => (
                25 + (index as u8 % 7) * 10,
                "in_progress",
                "in_progress",
                Some(add_hours(now, index + 1)),
            ),
            26..=31 => {
                let p = index as u8 % 2 * 30;
                (
                    p,
                    if p == 0 { "not_started" } else { "in_progress" },
                    "overdue",
                    Some(add_hours(now, -(index - 24))),
                )
            }
            _ if index % 4 == 0 => (0, "not_started", "not_started", None),
            _ => (
                0,
                "not_started",
                "not_started",
                Some(add_days(now, index - 30)),
            ),
        };
        let priority = match index % 3 {
            0 => "high",
            1 => "medium",
            _ => "low",
        };
        let task_id = format!("simulation-task-{index:02}");
        transaction.execute(
            "INSERT OR IGNORE INTO tasks (id, title, description, category, progress, status, due_at, priority) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![task_id, title, description, category, progress, stored_status, due_at.map(format_utc_rfc3339), priority],
        )?;
        history_fixtures.push((task_id.clone(), progress, history_status, index));
        for tag in [category, if index % 4 == 0 { "Urgente" } else { "Rotina" }] {
            transaction.execute(
                "INSERT OR IGNORE INTO task_tags (task_id, tag) VALUES (?1, ?2)",
                params![task_id, tag],
            )?;
        }
    }

    let event_titles = [
        "Reunião do Projeto",
        "Estudar Estruturas de Dados",
        "Academia",
        "Consulta médica",
        "Planejar a semana",
        "Revisão de orçamento",
    ];
    let system_tz = TimeZone::system();
    let base_date = local_date_from_utc(now);

    for index in 0..15_i64 {
        let day_offset = index - 7;
        let day = local_date_from_utc(add_days(now, day_offset));
        let hour = (8 + (index * 3 % 12)) as i8;
        let starts_at = day
            .at(hour, 0, 0, 0)
            .to_zoned_datetime(system_tz.clone())
            .expect("valid fixture hour")
            .timestamp();
        let ends_at = add_hours(starts_at, 1);
        let title = event_titles[index as usize % event_titles.len()];
        let category = if index % 3 == 0 {
            "Trabalho"
        } else if index % 3 == 1 {
            "Estudo"
        } else {
            "Saúde"
        };
        transaction.execute(
            "INSERT OR IGNORE INTO calendar_events (id, title, category, description, starts_at, ends_at, reminder_minutes) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                format!("simulation-event-{index:02}"),
                title,
                category,
                format!("Evento sintético de teste #{index:02}."),
                format_utc_rfc3339(starts_at),
                format_utc_rfc3339(ends_at),
                Some([15_u16, 30, 60][index as usize % 3])
            ],
        )?;
    }
    let next_day = local_date_from_utc(add_days(now, 1));
    let overlap_start = next_day
        .at(8, 30, 0, 0)
        .to_zoned_datetime(system_tz.clone())
        .expect("valid overlapping fixture start")
        .timestamp();
    transaction.execute(
        "INSERT OR IGNORE INTO calendar_events (id, title, category, description, starts_at, ends_at, reminder_minutes) VALUES ('simulation-event-overlap', 'Preparar reunião', 'Trabalho', 'Evento intencionalmente sobreposto para teste de layout.', ?1, ?2, 15)",
        params![
            format_utc_rfc3339(overlap_start),
            format_utc_rfc3339(add_hours(overlap_start, 1))
        ],
    )?;

    let notifications = [
        (
            "Prazo próximo",
            "Uma tarefa vence em breve.",
            "Tarefas",
            "error",
            false,
        ),
        (
            "Evento confirmado",
            "Reunião adicionada à agenda.",
            "Agenda",
            "info",
            false,
        ),
        (
            "Tarefa concluída",
            "Uma tarefa foi concluída.",
            "Tarefas",
            "success",
            true,
        ),
        (
            "Atenção ao prazo",
            "Uma tarefa está atrasada.",
            "Tarefas",
            "warning",
            true,
        ),
        (
            "Backup realizado",
            "Dados de teste preservados.",
            "Sistema",
            "info",
            true,
        ),
        (
            "Lembrete diário",
            "Revise suas prioridades.",
            "Tarefas",
            "info",
            true,
        ),
        (
            "Meta semanal atingida",
            "Você concluiu sua meta semanal.",
            "Relatórios",
            "success",
            true,
        ),
        (
            "Sincronização local",
            "Os dados estão disponíveis neste dispositivo.",
            "Sistema",
            "info",
            true,
        ),
    ];
    for (index, (title, message, category, severity, is_read)) in notifications.iter().enumerate() {
        transaction.execute(
            "INSERT OR IGNORE INTO notifications (id, title, message, category, severity, is_read, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                format!("simulation-notice-{index:02}"),
                title,
                message,
                category,
                severity,
                is_read,
                format_utc_rfc3339(add_hours(now, -(index as i64 * 3)))
            ],
        )?;
    }

    let backup_at = base_date
        .at(2, 15, 0, 0)
        .to_zoned_datetime(system_tz.clone())
        .expect("valid fixture backup time")
        .timestamp();
    transaction.execute(
        "INSERT OR IGNORE INTO backups (id, completed_at, status, location) VALUES (?1, ?2, 'completed', 'test-profile')",
        params![
            format!("simulation-backup-{base_date}"),
            format_utc_rfc3339(backup_at)
        ],
    )?;

    let noon_today = base_date
        .at(12, 0, 0, 0)
        .to_zoned_datetime(system_tz)
        .expect("valid fixture time")
        .timestamp();
    for (task_id, progress, status, index) in history_fixtures {
        let recorded = if status == "overdue" {
            now
        } else {
            add_days(noon_today, -(index % 14))
        };
        transaction.execute(
            "INSERT OR IGNORE INTO task_history (id, task_id, progress, status, recorded_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                format!("simulation-history-{index:02}"),
                task_id,
                progress,
                status,
                format_utc_rfc3339(recorded)
            ],
        )?;
    }

    transaction.commit()
}

#[cfg(test)]
mod tests {
    use super::seed_simulation_data;
    use crate::{
        application::{
            ports::SystemHealthProvider,
            use_cases::{
                CreateCalendarEvent, CreateTask, CreateTaskInput, GetDashboard,
                MarkAllNotificationsRead, UpdateTaskProgress,
            },
        },
        domain::{
            task::{TaskPriority, TaskStatus},
            time::parse_timestamp_utc,
        },
        infrastructure::persistence::{
            encrypted_sqlite::EncryptedDatabase,
            repositories::{
                SqliteCalendarEventRepository, SqliteNotificationRepository,
                SqliteSystemHealthProvider, SqliteTaskRepository,
            },
        },
    };

    #[test]
    fn seed_is_valid_repeatable_and_exercises_realistic_states() {
        let mut database = EncryptedDatabase::open(":memory:", "simulation-test-key").unwrap();
        let now = parse_timestamp_utc("2025-05-24T14:32:00Z").unwrap();
        seed_simulation_data(database.connection_mut(), now).unwrap();
        seed_simulation_data(database.connection_mut(), now).unwrap();
        let connection = database.connection();
        let counts: (i64, i64, i64, i64) = connection.query_row(
            "SELECT (SELECT count(*) FROM tasks), (SELECT count(*) FROM calendar_events), (SELECT count(*) FROM notifications), (SELECT count(*) FROM task_history)",
            [], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        ).unwrap();
        assert_eq!(counts, (42, 16, 8, 42));
        let integrity: String = connection
            .query_row("PRAGMA integrity_check", [], |row| row.get(0))
            .unwrap();
        assert_eq!(integrity, "ok");
    }

    #[test]
    fn simulated_days_preserve_encrypted_data_and_recalculate_deadlines_after_reopen() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("synthetic-profile.sqlite3");
        let day_one = parse_timestamp_utc("2025-05-24T14:32:00Z").unwrap();
        let day_three = parse_timestamp_utc("2025-05-26T16:00:00Z").unwrap();
        let connection = EncryptedDatabase::open(&path, "simulation-only-test-key")
            .unwrap()
            .into_shared_connection();
        seed_simulation_data(&mut connection.lock(), day_one).unwrap();
        let task_repository = SqliteTaskRepository::new(connection.clone());
        let created = CreateTask::new(task_repository.clone())
            .execute_at(
                CreateTaskInput {
                    title: "Enviar orçamento".into(),
                    description: Some("Revisar valores antes do envio".into()),
                    category: "Finanças".into(),
                    due_at: Some("2025-05-25T15:00:00Z".into()),
                    priority: TaskPriority::High,
                    tags: vec!["Prazo".into()],
                },
                day_one,
            )
            .unwrap();
        assert_eq!(created.status, TaskStatus::NotStarted);
        let overdue = UpdateTaskProgress::new(task_repository.clone())
            .execute_at(&created.id, 50, day_three)
            .unwrap();
        assert_eq!(overdue.status, TaskStatus::Overdue);
        CreateCalendarEvent::new(SqliteCalendarEventRepository::new(connection.clone()))
            .execute(crate::application::use_cases::CalendarEventInput {
                title: "Revisão semanal".into(),
                category: "Trabalho".into(),
                description: None,
                starts_at: "2025-05-27T09:00:00Z".into(),
                ends_at: "2025-05-27T10:00:00Z".into(),
                reminder_minutes: Some(30),
            })
            .unwrap();
        MarkAllNotificationsRead::new(SqliteNotificationRepository::new(connection.clone()))
            .execute()
            .unwrap();
        drop(task_repository);
        drop(connection);

        let connection = EncryptedDatabase::open(&path, "simulation-only-test-key")
            .unwrap()
            .into_shared_connection();
        let snapshot = GetDashboard::new(
            SqliteTaskRepository::new(connection.clone()),
            SqliteNotificationRepository::new(connection.clone()),
            SqliteSystemHealthProvider::new(connection.clone()),
            SqliteCalendarEventRepository::new(connection.clone()),
        )
        .execute_at(day_three)
        .unwrap();
        let saved = snapshot
            .tasks
            .iter()
            .find(|task| task.id == created.id)
            .unwrap();
        assert_eq!(saved.status, TaskStatus::Overdue);
        assert_eq!(saved.priority, TaskPriority::High);
        assert_eq!(saved.tags, vec!["Prazo"]);
        assert!(snapshot.notifications.iter().all(|item| item.is_read));
        assert!(snapshot
            .events
            .iter()
            .any(|event| event.title == "Revisão semanal"));
        assert!(snapshot.historical_data_available);
        let integrity: String = connection
            .lock()
            .query_row("PRAGMA integrity_check", [], |row| row.get(0))
            .unwrap();
        assert_eq!(integrity, "ok");
        let health = SqliteSystemHealthProvider::new(connection)
            .get_health()
            .unwrap();
        assert_eq!(health.database_status, "available");
    }
}
