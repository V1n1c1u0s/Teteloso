use chrono::{Duration, NaiveDateTime};
use rusqlite::{params, Connection};

/// Seeds only an explicitly selected disposable test profile. IDs are stable so reruns are idempotent.
pub fn seed_simulation_data(
    connection: &mut Connection,
    now: NaiveDateTime,
) -> rusqlite::Result<()> {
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
        let (progress, status, due_at) = match index {
            0..=11 => (
                100,
                "completed",
                Some(now - Duration::days((index % 5) + 1)),
            ),
            12..=25 => (
                25 + (index as u8 % 7) * 10,
                "in_progress",
                Some(now + Duration::hours(index + 1)),
            ),
            26..=31 => (
                index as u8 % 2 * 30,
                "overdue",
                Some(now - Duration::hours(index - 24)),
            ),
            _ if index % 4 == 0 => (0, "not_started", None),
            _ => (0, "not_started", Some(now + Duration::days(index - 30))),
        };
        let priority = match index % 3 {
            0 => "high",
            1 => "medium",
            _ => "low",
        };
        let task_id = format!("simulation-task-{index:02}");
        transaction.execute(
            "INSERT OR IGNORE INTO tasks (id, title, description, category, progress, status, due_at, priority) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![task_id, title, description, category, progress, status, due_at.map(|value| value.format("%Y-%m-%dT%H:%M:%S").to_string()), priority],
        )?;
        history_fixtures.push((task_id.clone(), progress, status, index));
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
    for index in 0..15_i64 {
        let day_offset = index - 7;
        let day = now.date() + Duration::days(day_offset);
        let hour = 8 + (index * 3 % 12);
        let starts_at = day
            .and_hms_opt(hour as u32, 0, 0)
            .expect("valid fixture hour");
        let ends_at = starts_at + Duration::hours(1);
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
            params![format!("simulation-event-{index:02}"), title, category, format!("Evento sintético de teste #{index:02}."), starts_at.format("%Y-%m-%dT%H:%M:%S").to_string(), ends_at.format("%Y-%m-%dT%H:%M:%S").to_string(), Some([15_u16, 30, 60][index as usize % 3])],
        )?;
    }
    let overlap_start = (now.date() + Duration::days(1))
        .and_hms_opt(8, 30, 0)
        .expect("valid overlapping fixture start");
    transaction.execute(
        "INSERT OR IGNORE INTO calendar_events (id, title, category, description, starts_at, ends_at, reminder_minutes) VALUES ('simulation-event-overlap', 'Preparar reunião', 'Trabalho', 'Evento intencionalmente sobreposto para teste de layout.', ?1, ?2, 15)",
        params![overlap_start.format("%Y-%m-%dT%H:%M:%S").to_string(), (overlap_start + Duration::hours(1)).format("%Y-%m-%dT%H:%M:%S").to_string()],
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
            params![format!("simulation-notice-{index:02}"), title, message, category, severity, is_read, (now - Duration::hours(index as i64 * 3)).format("%Y-%m-%d %H:%M:%S").to_string()],
        )?;
    }

    let backup_at = now
        .date()
        .and_hms_opt(2, 15, 0)
        .expect("valid fixture backup time");
    transaction.execute(
        "INSERT OR IGNORE INTO backups (id, completed_at, status, location) VALUES (?1, ?2, 'completed', 'test-profile')",
        params![format!("simulation-backup-{}", now.date()), backup_at.format("%Y-%m-%d %H:%M:%S").to_string()],
    )?;

    for (task_id, progress, status, index) in history_fixtures {
        let recorded = if status == "overdue" {
            now
        } else {
            now.date()
                .and_hms_opt(12, 0, 0)
                .expect("valid fixture time")
                - Duration::days(index % 14)
        };
        transaction.execute(
            "INSERT OR IGNORE INTO task_history (id, task_id, progress, status, recorded_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![format!("simulation-history-{index:02}"), task_id, progress, status, recorded.format("%Y-%m-%d %H:%M:%S").to_string()],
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
        domain::task::{TaskPriority, TaskStatus},
        infrastructure::persistence::{
            encrypted_sqlite::EncryptedDatabase,
            repositories::{
                SqliteCalendarEventRepository, SqliteNotificationRepository,
                SqliteSystemHealthProvider, SqliteTaskRepository,
            },
        },
    };
    use chrono::NaiveDate;

    #[test]
    fn seed_is_valid_repeatable_and_exercises_realistic_states() {
        let mut database = EncryptedDatabase::open(":memory:", "simulation-test-key").unwrap();
        let now = NaiveDate::from_ymd_opt(2025, 5, 24)
            .unwrap()
            .and_hms_opt(14, 32, 0)
            .unwrap();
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
        let day_one = NaiveDate::from_ymd_opt(2025, 5, 24)
            .unwrap()
            .and_hms_opt(14, 32, 0)
            .unwrap();
        let day_three = NaiveDate::from_ymd_opt(2025, 5, 26)
            .unwrap()
            .and_hms_opt(16, 0, 0)
            .unwrap();
        let connection = EncryptedDatabase::open(&path, "simulation-only-test-key")
            .unwrap()
            .into_shared_connection();
        seed_simulation_data(&mut connection.lock().unwrap(), day_one).unwrap();
        let task_repository = SqliteTaskRepository::new(connection.clone());
        let created = CreateTask::new(task_repository.clone())
            .execute_at(
                CreateTaskInput {
                    title: "Enviar orçamento".into(),
                    description: Some("Revisar valores antes do envio".into()),
                    category: "Finanças".into(),
                    due_at: Some("2025-05-25T15:00:00".into()),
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
                starts_at: "2025-05-27T09:00:00".into(),
                ends_at: "2025-05-27T10:00:00".into(),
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
            .unwrap()
            .query_row("PRAGMA integrity_check", [], |row| row.get(0))
            .unwrap();
        assert_eq!(integrity, "ok");
        let health = SqliteSystemHealthProvider::new(connection)
            .get_health()
            .unwrap();
        assert_eq!(health.database_status, "available");
    }
}
