// Пусть есть логи:
// System(requestid):
// - trace
// - error
// App(requestid):
// - trace
// - error
// - journal (человекочитаемая сводка)

// Есть прототип штуки, которая умеет:
// - парсить логи
// - фильтровать
//  -- по requestid
//  -- по ошибкам
//  -- по изменению счёта (купить/продать)

// Модель данных:
// - Пользователь (userid, имя)
// - Вещи
//  -- Предмет (assetid, название)
//  -- Набор (assetid, количество)
//      comment{-- Собственность (assetid, userid владельца, количество)}
//  -- Таблица предложения (assetid на assetid, userid продавца)
//  -- Таблица спроса (assetid на assetid, userid покупателя)
// - Операция App
//  -- Journal
//   --- Создать пользователя userid с уставным капиталом от 10usd и выше
//   --- Удалить пользователя
//   --- Зарегистрировать assetid с ликвидностью от 50usd
//   --- Удалить assetid (весь asset должен принадлежать пользователю)
//   --- Внести usd для userid (usd (aka доллар сша) - это тип asset)
//   --- Вывести usd для userid
//   --- Купить asset
//   --- Продать asset
//  -- Trace
//   --- Соединить с биржей
//   --- Получить данные с биржи
//   --- Локальная проверка корректности (упреждение ошибок в ответе)
//   --- Отправить запрос в биржу
//   --- Получить ответ от биржи
//  -- Error
//   --- нет asset
//   --- системная ошибка
// - Операция System
//  -- Trace
//   --- Отправить запрос
//   --- Получить ответ
//  -- Error
//   --- нет сети
//   --- отказано в доступе
fn main() {
    // env_logger::init(); 
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init(); // для тестирования
    log::info!("Placeholder для экспериментов с cli");

    let parsing_demo = r#"[UserBackets{"user_id":"Bob","backets":[Backet{"asset_id":"milk","count":3,},],},]"#;
    match analysis::parse::just_parse::<analysis::parse::Announcements>(parsing_demo) {
        Ok(announcements) => log::debug!("demo-parsed: {:?}", announcements),
        Err(_) => {
            log::error!("Не удалось распарсить демонстрационную строку");
            return;
        }
    }

    let args = std::env::args().collect::<Vec<_>>();
    if args.len() < 2 {
        log::error!("Использование: cargo run <path-to-log-file>");
        return;
    }

    let filename = &args[1];
    let current_dir = match std::env::current_dir() {
        Ok(path) => path,
        Err(err) => {
            log::error!("Не удалось получить текущую директорию: {err}");
            return;
        }
    };
    log::info!(
        "Trying opening file '{}' from directory '{}'",
        filename,
        current_dir.to_string_lossy()
    );
    let file = match std::fs::File::open(filename) {
        Ok(file) => file,
        Err(err) => {
            log::error!("Не удалось открыть файл '{}': {err}", filename);
            return;
        }
    };

    let logs = analysis::read_log(file, analysis::ReadMode::All, vec![]);
    log::info!("got logs:");
    logs.iter().for_each(|parsed| log::info!("  {:?}", parsed));
}
