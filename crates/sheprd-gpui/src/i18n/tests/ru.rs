use super::*;

#[test]
fn russian_is_available_and_formats_messages() {
    let locale: Locale = "ru".parse().unwrap();
    assert!(available().contains(&locale));
    assert_eq!(endonym(&locale), "Русский");
    show(&locale);

    assert_eq!(fl!("settings-title"), "Настройки");
    assert_eq!(fl!("security-title"), "Безопасность");
}

/// Russian `[one]` covers 21, 31 and 101 as well as 1, so a branch that
/// prints a literal "1" would show "1 файл" for 21 files.
#[test]
fn russian_plural_branches_show_counts_above_twenty() {
    let locale: Locale = "ru".parse().unwrap();
    show(&locale);

    for count in [21, 31, 101] {
        let number = format!("\u{2068}{count}\u{2069}");
        assert_eq!(
            fl!("automations-recent-count", count = count),
            format!("{number} недавний запуск")
        );
        assert_eq!(
            fl!("space-automations-header", count = count),
            format!("Выбрано {number} пространство")
        );
        assert_eq!(
            fl!("usage-activity-across", sessions = count, machines = count),
            format!("В {number} сессии · на {number} машине")
        );
    }
}

#[test]
fn russian_resolves_through_system_and_direct_selection() {
    let russian: Locale = "ru".parse().unwrap();
    for tag in ["ru", "ru-RU"] {
        let requested = [tag.parse().unwrap()];
        assert_eq!(resolve(&Language::System, &requested), russian);
        assert_eq!(
            resolve(&Language::Locale(requested[0].clone().into()), &requested),
            russian
        );
    }
}
