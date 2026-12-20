//! UI strings for ru/uk/en with fallback to ru.

pub struct Lang {
    pub code: &'static str,
    pub texts: &'static [(&'static str, &'static str)],
    pub sizes: &'static [&'static str],
    pub colors: &'static [&'static str],
}

impl Lang {
    pub fn get(&self, key: &'static str) -> &'static str {
        for (k, v) in self.texts {
            if *k == key {
                return v;
            }
        }
        for (k, v) in RU.texts {
            if *k == key {
                return v;
            }
        }
        key
    }
}

static RU: Lang = Lang {
    code: "ru",
    sizes: &["Маленький", "Средний", "Большой", "Огромный"],
    colors: &["Оранжевый", "Мятный", "Лавандовый", "Небесный", "Розовый", "Графит", "Амням", "Зимний", "Лунный"],
    texts: &[
        ("show", "Показать Clawd"),
        ("ask", "Спросить Clawd…"),
        ("size", "Размер"),
        ("color", "Окрас"),
        ("language", "Язык"),
        ("ai_model", "Модель ИИ"),
        ("ai_cloud", "Облако — Gemma 26B"),
        ("ai_local", "Локально — Gemma 4 E2B"),
        ("gravity", "Гравитация"),
        ("wander", "Гуляет сам"),
        ("phrases", "Разговаривает"),
        ("hop", "Прыжки"),
        ("settings", "Настройки…"),
        ("clear_history", "Очистить историю ИИ"),
        ("ai_settings", "Настройки ИИ…"),
        ("quit", "Выход"),
        ("language_ru", "Русский"),
        ("language_uk", "Українська"),
        ("language_en", "English"),
        ("chat_title", "Спроси у "),
        ("chat_placeholder", "Напиши сообщение…"),
        ("chat_clear", "Очистить историю"),
        ("chat_send", "Спросить"),
        ("cancel", "Отмена"),
        ("save", "Сохранить"),
        ("pet_settings", "Настройки Clawd"),
        ("sleep", "Засыпает"),
        ("sleep_1m", "Через 1 минуту"),
        ("sleep_3m", "Через 3 минуты"),
        ("sleep_10m", "Через 10 минут"),
        ("sleep_never", "Никогда"),
        ("settings_hint", "Смени язык, резко встряхнув питомца при перетаскивании"),
        ("ai_settings_title", "Настройки ИИ"),
        ("ai_enabled", "Включить ИИ"),
        ("ai_thoughts", "Случайные мысли ИИ"),
        ("api_url", "Адрес API"),
        ("api_key", "API-ключ"),
        ("model", "Модель"),
        ("timeout", "Таймаут"),
        ("timeout_suffix", " с"),
        ("persona", "Характер"),
        ("persona_hint", "Пусто — стандартный дружелюбный Clawd"),
        ("thought_prompt", "Поделись короткой случайной мыслью (до 120 символов), будто думаешь вслух. Ответь только самой мыслью."),
        ("ai_mode_hint", "Режим «Облако/Локально» переключается в трее: «Модель ИИ»."),
        ("key_from_env", "Ключ задан через .env"),
        ("insecure_url", "Внимание: соединение по HTTP не зашифровано. Используй HTTPS, если это не локальный сервер."),
        ("color_prefix", "Окрас: "),
        ("ai_local_on", "ИИ: локальная Gemma 4 E2B"),
        ("ai_cloud_on", "ИИ: облачная Gemma"),
        ("settings_saved", "Настройки сохранены"),
        ("ai_settings_saved", "Настройки ИИ сохранены"),
        ("history_cleared", "История очищена"),
        ("thinking", "Думаю…"),
        ("ai_prefix", "ИИ: "),
        ("no_reply", "нет ответа"),
        ("language_switched", "Язык изменён: русский"),
        ("ai_not_configured", "ИИ не настроен: открой «Настройки ИИ» в трее"),
        ("ai_empty", "пустой ответ модели"),
        ("ai_local_down", "локальный Ollama не запущен ({base})"),
        ("max_tokens", "Макс. токенов"),
        ("temperature", "Температура"),
        ("thought_interval", "Интервал мыслей (мин)"),
        ("accessory", "Аксессуар"),
        ("accessory_none", "Нет"),
        ("accessory_hat", "Шапка"),
        ("accessory_bow", "Бантик"),
        ("copy", "Копировать"),
        ("test_connection", "Тест подключения"),
        ("connection_ok", "Соединение OK"),
        ("sleep_now", "Спать сейчас"),
        ("autostart", "Автозапуск"),
        ("opacity", "Прозрачность"),
        ("click_through", "Click-through"),
        ("mute", "Без звука"),
        ("update_check", "Проверять обновления"),
        ("check_updates", "Проверить обновления"),
            ("feed", "Покормить"),
        ("dance", "Танец"),
    ],
};

static UK: Lang = Lang {
    code: "uk",
    sizes: &["Маленький", "Середній", "Великий", "Гігантський"],
    colors: &["Помаранчевий", "М'ятний", "Лавандовий", "Небесний", "Рожевий", "Графіт", "Амням", "Зимовий", "Місячний"],
    texts: &[
        ("show", "Показати Clawd"),
        ("ask", "Запитати Clawd…"),
        ("size", "Розмір"),
        ("color", "Забарвлення"),
        ("language", "Мова"),
        ("ai_model", "Модель ШІ"),
        ("ai_cloud", "Хмара — Gemma 26B"),
        ("ai_local", "Локально — Gemma 4 E2B"),
        ("gravity", "Гравітація"),
        ("wander", "Гуляє сам"),
        ("phrases", "Розмовляє"),
        ("hop", "Стрибки"),
        ("settings", "Налаштування…"),
        ("clear_history", "Очистити історію ШІ"),
        ("ai_settings", "Налаштування ШІ…"),
        ("quit", "Вихід"),
        ("language_ru", "Російська"),
        ("language_uk", "Українська"),
        ("language_en", "English"),
        ("chat_title", "Запитай у "),
        ("chat_placeholder", "Напиши повідомлення…"),
        ("chat_clear", "Очистити історію"),
        ("chat_send", "Запитати"),
        ("cancel", "Скасувати"),
        ("save", "Зберегти"),
        ("pet_settings", "Налаштування Clawd"),
        ("sleep", "Засинає"),
        ("sleep_1m", "Через 1 хвилину"),
        ("sleep_3m", "Через 3 хвилини"),
        ("sleep_10m", "Через 10 хвилин"),
        ("sleep_never", "Ніколи"),
        ("settings_hint", "Зміни мову, різко струснувши улюбленця під час перетягування"),
        ("ai_settings_title", "Налаштування ШІ"),
        ("ai_enabled", "Увімкнути ШІ"),
        ("ai_thoughts", "Випадкові думки ШІ"),
        ("api_url", "Адреса API"),
        ("api_key", "API-ключ"),
        ("model", "Модель"),
        ("timeout", "Тайм-аут"),
        ("timeout_suffix", " с"),
        ("persona", "Характер"),
        ("persona_hint", "Порожньо — стандартний дружній Clawd"),
        ("thought_prompt", "Поділись короткою випадковою думкою (до 120 символів), ніби думаєш вголос. Відповідай лише думкою."),
        ("ai_mode_hint", "Режим «Хмара/Локально» перемикається в треї: «Модель ШІ»."),
        ("key_from_env", "Ключ задано через .env"),
        ("insecure_url", "Увага: з'єднання через HTTP не зашифроване. Використовуй HTTPS, якщо це не локальний сервер."),
        ("color_prefix", "Забарвлення: "),
        ("ai_local_on", "ШІ: локальна Gemma 4 E2B"),
        ("ai_cloud_on", "ШІ: хмарна Gemma"),
        ("settings_saved", "Налаштування збережено"),
        ("ai_settings_saved", "Налаштування ШІ збережено"),
        ("history_cleared", "Історію очищено"),
        ("thinking", "Думаю…"),
        ("ai_prefix", "ШІ: "),
        ("no_reply", "немає відповіді"),
        ("language_switched", "Мову змінено: українська"),
        ("ai_not_configured", "ШІ не налаштований: відкрий «Налаштування ШІ» в треї"),
        ("ai_empty", "порожня відповідь моделі"),
        ("ai_local_down", "локальна Ollama не запущена ({base})"),
        ("max_tokens", "Макс. токенів"),
        ("temperature", "Температура"),
        ("thought_interval", "Інтервал думок (хв)"),
        ("accessory", "Аксесуар"),
        ("accessory_none", "Нема"),
        ("accessory_hat", "Шапка"),
        ("accessory_bow", "Бантик"),
        ("copy", "Копіювати"),
        ("test_connection", "Тест підключення"),
        ("connection_ok", "Підключення OK"),
        ("sleep_now", "Спати зараз"),
        ("autostart", "Автозапуск"),
        ("opacity", "Прозорість"),
        ("click_through", "Click-through"),
        ("mute", "Без звуку"),
        ("update_check", "Перевіряти оновлення"),
        ("check_updates", "Перевірити оновлення"),
            ("feed", "Годувати"),
        ("dance", "Танець"),
    ],
};

static EN: Lang = Lang {
    code: "en",
    sizes: &["Small", "Medium", "Large", "Huge"],
    colors: &["Orange", "Mint", "Lavender", "Sky", "Pink", "Graphite", "Om Nom", "Winter", "Moon"],
    texts: &[
        ("show", "Show Clawd"),
        ("ask", "Ask Clawd…"),
        ("size", "Size"),
        ("color", "Color"),
        ("language", "Language"),
        ("ai_model", "AI model"),
        ("ai_cloud", "Cloud — Gemma 26B"),
        ("ai_local", "Local — Gemma 4 E2B"),
        ("gravity", "Gravity"),
        ("wander", "Wanders around"),
        ("phrases", "Talks"),
        ("hop", "Jumps"),
        ("settings", "Settings…"),
        ("clear_history", "Clear AI history"),
        ("ai_settings", "AI settings…"),
        ("quit", "Quit"),
        ("language_ru", "Russian"),
        ("language_uk", "Ukrainian"),
        ("language_en", "English"),
        ("chat_title", "Ask "),
        ("chat_placeholder", "Type a message…"),
        ("chat_clear", "Clear history"),
        ("chat_send", "Ask"),
        ("cancel", "Cancel"),
        ("save", "Save"),
        ("pet_settings", "Clawd settings"),
        ("sleep", "Falls asleep"),
        ("sleep_1m", "After 1 minute"),
        ("sleep_3m", "After 3 minutes"),
        ("sleep_10m", "After 10 minutes"),
        ("sleep_never", "Never"),
        ("settings_hint", "Change the language by shaking the pet sharply while dragging"),
        ("ai_settings_title", "AI settings"),
        ("ai_enabled", "Enable AI"),
        ("ai_thoughts", "Random AI thoughts"),
        ("api_url", "API URL"),
        ("api_key", "API key"),
        ("model", "Model"),
        ("timeout", "Timeout"),
        ("timeout_suffix", " s"),
        ("persona", "Personality"),
        ("persona_hint", "Empty — the default friendly Clawd"),
        ("thought_prompt", "Share a short random thought (under 120 characters) as if thinking aloud. Reply with only the thought."),
        ("ai_mode_hint", "Cloud/Local mode is switched in the tray: “AI model”."),
        ("key_from_env", "Key is provided by .env"),
        ("insecure_url", "Warning: this HTTP connection is not encrypted. Use HTTPS unless this is a local server."),
        ("color_prefix", "Color: "),
        ("ai_local_on", "AI: local Gemma 4 E2B"),
        ("ai_cloud_on", "AI: cloud Gemma"),
        ("settings_saved", "Settings saved"),
        ("ai_settings_saved", "AI settings saved"),
        ("history_cleared", "History cleared"),
        ("thinking", "Thinking…"),
        ("ai_prefix", "AI: "),
        ("no_reply", "no response"),
        ("language_switched", "Language changed: English"),
        ("ai_not_configured", "AI is not configured: open “AI settings” in the tray"),
        ("ai_empty", "empty model response"),
        ("ai_local_down", "local Ollama is not running ({base})"),
        ("max_tokens", "Max tokens"),
        ("temperature", "Temperature"),
        ("thought_interval", "Thought interval (min)"),
        ("accessory", "Accessory"),
        ("accessory_none", "None"),
        ("accessory_hat", "Hat"),
        ("accessory_bow", "Bow"),
        ("copy", "Copy"),
        ("test_connection", "Test connection"),
        ("connection_ok", "Connection OK"),
        ("sleep_now", "Sleep now"),
        ("autostart", "Autostart"),
        ("opacity", "Opacity"),
        ("click_through", "Click-through"),
        ("mute", "Mute"),
        ("update_check", "Check for updates"),
        ("check_updates", "Check for updates"),
            ("feed", "Feed"),
        ("dance", "Dance"),
    ],
};

pub fn ui(lang: &str) -> &'static Lang {
    for l in [&RU, &UK, &EN] {
        if l.code == lang {
            return l;
        }
    }
    &RU
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn i18n_keys_match() {
        let base: Vec<&str> = RU.texts.iter().map(|(k, _)| *k).collect();
        for lang in [&UK, &EN] {
            let keys: Vec<&str> = lang.texts.iter().map(|(k, _)| *k).collect();
            assert_eq!(keys.len(), base.len());
            for k in &keys {
                assert!(base.contains(k), "missing key {k}");
            }
        }
        assert_eq!(RU.sizes.len(), UK.sizes.len());
        assert_eq!(RU.colors.len(), UK.colors.len());
    }

    #[test]
    fn ui_fallback() {
        assert_eq!(ui("xx").code, "ru");
        assert_eq!(ui("en").code, "en");
    }
}
