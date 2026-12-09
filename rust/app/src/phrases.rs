//! Port of phrases.py - pet phrases and AI persona presets per language.

pub struct Phrases {
    pub hello: &'static [&'static str],
    pub idle: &'static [&'static str],
    pub tap: &'static [&'static str],
    pub annoyed: &'static [&'static str],
    pub pet: &'static [&'static str],
    pub drag: &'static [&'static str],
    pub throw: &'static [&'static str],
    pub dizzy: &'static [&'static str],
    pub wake: &'static [&'static str],
    pub dream: &'static [&'static str],
    pub jump: &'static [&'static str],
    pub ai_off: &'static [&'static str],
    pub eat: &'static [&'static str],
    pub dance: &'static [&'static str],
    pub yawn: &'static [&'static str],
    pub sneeze: &'static [&'static str],
    pub love: &'static [&'static str],
}

static RU: Phrases = Phrases {
    hello: &["Привет!", "Я Clawd!", "О, это ты!"],
    idle: &[
        "Чем помочь?",
        "Хм…",
        "Думаю…",
        "Можно я тут посижу?",
        "Ты молодец!",
        "Не забудь попить воды",
        "Пип-пип!",
        "*оглядывается*",
        "Пишу код… шучу",
    ],
    tap: &["Ой!", "Эй!", "Чего?", "Я тут!", "Хи!"],
    annoyed: &["Хватит тыкать!", "Щекотно же!", "Ну всё, обиделся", "Эй, полегче!"],
    pet: &["Мрр…", "Ещё!", "Приятно ♥", "Хи-хи", "Лучший день!", "♥♥♥"],
    drag: &["Ааа!", "Куда мы?", "Поставь меня!"],
    throw: &["Уиии!", "Я лечу!", "Ваааа!"],
    dizzy: &["Голова кружится…", "@_@", "Где я?"],
    wake: &["А? Что?", "Я не спал!", "*зевает*"],
    dream: &[
        "Мне снится море из пикселей…",
        "А во сне я умею летать.",
        "Снится, будто я — большой кот.",
        "Вижу во сне бесконечный понедельник…",
        "Кто-то гладит меня по голове…",
        "Мне снится, что ты нажал «Сохранить».",
        "Сон: я программирую, а код работает.",
        "Снится тёплый коврик и много места.",
        "А если я — просто сон?..",
        "Вижу гору вкусных пикселей.",
        "Мне снится, что курсор — мой друг.",
        "Во сне я стал начальником мыши.",
        "Снится, что все окна свёрнуты. Красота.",
        "Кто-то шепчет: «Ты хороший пёс».",
        "Сон про отпуск на рабочем столе.",
        "Мне снится, что я не зависаю.",
        "Снится: 8 бит, а счастья — 64.",
        "Вижу сон, где ты поставил мне 10/10.",
    ],
    jump: &["Хоп!", "Йе!", "Ура!"],
    ai_off: &["Сначала настрой меня в трее", "Мне нужен ключ, хозяин"],
    eat: &["Ням-ням!", "Конфетка!", "Вкуснота ♥", "Ещё конфету!"],
    dance: &["Танцую!", "Тра-ля-ля!", "Лучший бит!"],
    yawn: &["Аааах…", "*зевает*", "Потягиваюсь…"],
    sneeze: &["Апчхи!", "Будь здоров!", "Ап-чхи!"],
    love: &["Обожаю тебя ♥", "Мур-мур!", "Ты лучший!"],
};

static UK: Phrases = Phrases {
    hello: &["Привіт!", "Я Clawd!", "О, це ти!"],
    idle: &[
        "Чим допомогти?",
        "Хм…",
        "Думаю…",
        "Можна я тут посиджу?",
        "Ти молодець!",
        "Не забудь випити води",
        "Піп-піп!",
        "*озирається*",
        "Пишу код… жартую",
    ],
    tap: &["Ой!", "Гей!", "Чого?", "Я тут!", "Хі!"],
    annoyed: &["Досить тицяти!", "Лоскотно ж!", "Ну все, ображений", "Гей, обережніше!"],
    pet: &["Мрр…", "Ще!", "Приємно ♥", "Хі-хі", "Найкращий день!", "♥♥♥"],
    drag: &["Ааа!", "Куди ми?", "Постав мене!"],
    throw: &["Уііі!", "Я лечу!", "Ваааа!"],
    dizzy: &["Голова паморочиться…", "@_@", "Де я?"],
    wake: &["А? Що?", "Я не спав!", "*зеває*"],
    dream: &[
        "Мені сниться море з пікселів…",
        "Уві сні я вмію літати.",
        "Сниться, ніби я — великий кіт.",
        "Бачу уві сні нескінченний понеділок…",
        "Хтось гладить мене по голові…",
        "Мені сниться, що ти натиснув «Зберегти».",
        "Сон: я програмую, а код працює.",
        "Сниться теплий килимок і багато місця.",
        "А якщо я — просто сон?..",
        "Бачу гору смачних пікселів.",
        "Мені сниться, що курсор — мій друг.",
        "Уві сні я став начальником миші.",
        "Сниться, що всі вікна згорнуті. Краса.",
        "Хтось шепоче: «Ти хороший пес».",
        "Сон про відпустку на робочому столі.",
        "Мені сниться, що я не зависаю.",
        "Сниться: 8 біт, а щастя — 64.",
        "Бачу сон, де ти поставив мені 10/10.",
    ],
    jump: &["Гоп!", "Є!", "Ура!"],
    ai_off: &["Спочатку налаштуй мене в треї", "Мені потрібен ключ, господарю"],
    eat: &["Ням-ням!", "Цукерка!", "Смакота ♥", "Ще цукерку!"],
    dance: &["Танцюю!", "Тра-ля-ля!", "Найкращий біт!"],
    yawn: &["Аааах…", "*позіхає*", "Потягуюся…"],
    sneeze: &["Апчхи!", "Будь здоров!", "Ап-чхи!"],
    love: &["Обожнюю тебе ♥", "Мур-мур!", "Ти найкращий!"],
};

static EN: Phrases = Phrases {
    hello: &["Hi!", "I'm Clawd!", "Oh, it's you!"],
    idle: &[
        "Need help?",
        "Hmm…",
        "Thinking…",
        "Mind if I sit here?",
        "You're doing great!",
        "Don't forget to drink water",
        "Beep-boop!",
        "*looks around*",
        "Writing code… just kidding",
    ],
    tap: &["Ow!", "Hey!", "What?", "I'm here!", "Hehe!"],
    annoyed: &["Stop poking me!", "That tickles!", "Fine, I'm offended", "Hey, easy!"],
    pet: &["Purr…", "More!", "That feels nice ♥", "Hehe", "Best day ever!", "♥♥♥"],
    drag: &["Whoa!", "Where are we going?", "Put me down!"],
    throw: &["Wheee!", "I'm flying!", "Ahhh!"],
    dizzy: &["My head is spinning…", "@_@", "Where am I?"],
    wake: &["Huh? What?", "I wasn't sleeping!", "*yawns*"],
    dream: &[
        "I dream of a sea of pixels…",
        "In my dream, I can fly.",
        "I dream I'm a big cat.",
        "Dreaming of an endless Monday…",
        "Someone is petting my head…",
        "I dream you pressed Save.",
        "A dream where I code and it works.",
        "Dreaming of a warm rug and lots of space.",
        "What if I'm just a dream?..",
        "I see a mountain of tasty pixels.",
        "In my dream, the cursor is my friend.",
        "I became the boss of the mouse in a dream.",
        "Dreaming that all windows are minimized. Beautiful.",
        "Someone whispers: “Good dog.”",
        "A dream about a vacation on the desktop.",
        "I dream that I don't freeze.",
        "Dreaming in 8 bits, happy in 64.",
        "I dream you gave me 10/10.",
    ],
    jump: &["Hop!", "Yay!", "Woohoo!"],
    ai_off: &["Configure me in the tray first", "I need a key, boss"],
    eat: &["Nom nom!", "Candy!", "Yummy ♥", "More candy!"],
    dance: &["Dancing!", "La la la!", "Best beat!"],
    yawn: &["Aaah…", "*yawns*", "Stretching…"],
    sneeze: &["Achoo!", "Bless me!", "Ah-choo!"],
    love: &["Love you ♥", "Purr…", "You are the best!"],
};

pub static DEFAULT_PERSONA_RU: &str = "Ты Clawd — маленький пиксельный питомец, который живёт на рабочем столе Windows. Ты весёлый, дружелюбный и немного шутник. Отвечай кратко (1–2 предложения), на русском языке, без markdown.";
pub static DEFAULT_PERSONA_UK: &str = "Ти Clawd — маленький піксельний улюбленець, який живе на робочому столі Windows. Ти веселий, дружній і трохи жартівник. Відповідай стисло (1–2 речення), українською мовою, без markdown.";
pub static DEFAULT_PERSONA_EN: &str = "You are Clawd — a tiny pixel pet living on the Windows desktop. You are cheerful, friendly, and a bit of a joker. Reply briefly (1–2 sentences) in English, without markdown.";

pub fn get_phrases(lang: &str) -> &'static Phrases {
    match lang {
        "uk" => &UK,
        "en" => &EN,
        _ => &RU,
    }
}

pub fn get_default_persona(lang: &str) -> &'static str {
    match lang {
        "uk" => DEFAULT_PERSONA_UK,
        "en" => DEFAULT_PERSONA_EN,
        _ => DEFAULT_PERSONA_RU,
    }
}

pub fn get_persona_preset(name: &str, lang: &str) -> &'static str {
    match (lang, name) {
        ("ru", "friendly") => "Ты Clawd — весёлый дружелюбный питомец. Кратко, по-русски, без markdown.",
        ("ru", "joker") => "Ты Clawd-шутник, шутишь в каждом ответе. Кратко, по-русски, без markdown.",
        ("ru", "strict") => "Ты Clawd, строгий помощник, отвечаешь по делу. Кратко, по-русски, без markdown.",
        ("ru", "helpful") => "Ты Clawd, полезный помощник, даёшь конкретные шаги. Кратко, по-русски, без markdown.",
        ("uk", "friendly") => "Ти Clawd — веселий дружній улюбленець. Стисло, українською, без markdown.",
        ("uk", "joker") => "Ти Clawd-жартівник, жартуєш у кожній відповіді. Стисло, українською, без markdown.",
        ("uk", "strict") => "Ти Clawd, строгий помічник, відповідаєш по суті. Стисло, українською, без markdown.",
        ("uk", "helpful") => "Ти Clawd, корисний помічник, даєш конкретні кроки. Стисло, українською, без markdown.",
        ("en", "friendly") => "You are Clawd — cheerful friendly pet. Briefly, in English, no markdown.",
        ("en", "joker") => "You are Clawd the joker, joke every reply. Briefly, in English, no markdown.",
        ("en", "strict") => "You are Clawd, a strict assistant, to the point. Briefly, in English, no markdown.",
        ("en", "helpful") => "You are Clawd, a helpful assistant, concrete steps. Briefly, in English, no markdown.",
        _ => "",
    }
}

pub fn list_persona_presets(lang: &str) -> Vec<&'static str> {
    // Every language ships the same preset names; kept for signature parity.
    let _ = lang;
    vec!["friendly", "joker", "strict", "helpful"]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_phrase_categories_present() {
        for lang in ["ru", "uk", "en"] {
            let p = get_phrases(lang);
            assert!(!p.eat.is_empty(), "eat missing for {lang}");
            assert!(!p.dance.is_empty(), "dance missing for {lang}");
            assert!(!p.yawn.is_empty(), "yawn missing for {lang}");
            assert!(!p.sneeze.is_empty(), "sneeze missing for {lang}");
            assert!(!p.love.is_empty(), "love missing for {lang}");
        }
    }

    fn keys(p: &Phrases) -> Vec<&str> {
        vec![
            p.hello[0], p.idle[0], p.tap[0], p.annoyed[0], p.pet[0], p.drag[0], p.throw[0],
            p.dizzy[0], p.wake[0], p.dream[0], p.jump[0], p.ai_off[0],
        ]
    }

    #[test]
    fn phrases_present_in_every_language() {
        for lang in ["ru", "uk", "en", "xx"] {
            let p = get_phrases(lang);
            assert!(!p.hello.is_empty());
            assert!(!p.dream.is_empty());
            for first in keys(p) {
                assert!(!first.is_empty());
            }
        }
        assert!(std::ptr::eq(get_phrases("xx"), &RU));
        assert!(!get_default_persona("ru").is_empty());
    }

    #[test]
    fn persona_presets() {
        assert!(!list_persona_presets("ru").is_empty());
        assert!(!get_persona_preset("friendly", "ru").is_empty());
        assert!(!get_persona_preset("joker", "en").is_empty());
    }
}
