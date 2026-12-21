//! The files `folio init` writes: a passing page folder with the four standard tabs. Pure: the loader writes them.

use std::fmt::Write as _;

/// A content language `folio init` knows how to write: code, switch label, name in itself.
const LANGUAGES: [(&str, &str, &str); 3] = [
    ("en", "EN", "English"),
    ("uk", "UK", "Українська"),
    ("ru", "RU", "Русский"),
];

/// The language codes `folio init --lang` accepts.
pub const INIT_LANGUAGES: [&str; 3] = ["en", "uk", "ru"];

/// The sample texts of one language.
struct Words {
    overview: &'static str,
    brand: &'static str,
    decisions: &'static str,
    questions: &'static str,
    title_suffix: &'static str,
    tagline: &'static str,
    d_title: &'static str,
    d_text: &'static str,
    d_why: &'static str,
    q_text: &'static str,
    q_default: &'static str,
    md_one: &'static str,
    md_one_body: &'static str,
    md_two: &'static str,
    md_two_body: &'static str,
    md_three: &'static str,
    md_three_body: &'static str,
    intro: &'static str,
}

const EN: Words = Words {
    overview: "Overview",
    brand: "Brand",
    decisions: "Decisions",
    questions: "Open questions",
    title_suffix: "overview",
    tagline: "One page that says what this is.",
    d_title: "Keep the overview in git",
    d_text: "The overview is built from its sources in this repo and committed with them.",
    d_why: "One offline file that stays current with the code.",
    q_text: "Who is the page for?",
    q_default: "The people who join the project.",
    md_one: "What it is",
    md_one_body: "Say in a few sentences what the project does and who it is for.",
    md_two: "Brand",
    md_two_body: "Name, logo and colours, or where the brand kit lives.",
    md_three: "How we decide",
    md_three_body: "Decisions are recorded with their reason; open questions carry a default that holds until answered.",
    intro: "In one line",
};

const UK: Words = Words {
    overview: "Огляд",
    brand: "Бренд",
    decisions: "Рішення",
    questions: "Відкриті питання",
    title_suffix: "огляд",
    tagline: "Одна сторінка про те, що це.",
    d_title: "Тримати огляд у git",
    d_text: "Огляд збирається з джерел у цьому репозиторії та комітиться разом із ними.",
    d_why: "Один офлайн-файл, що відповідає коду.",
    q_text: "Для кого ця сторінка?",
    q_default: "Для тих, хто приєднується до проєкту.",
    md_one: "Що це",
    md_one_body: "Кількома реченнями скажіть, що робить проєкт і для кого він.",
    md_two: "Бренд",
    md_two_body: "Назва, логотип і кольори або де лежить набір бренду.",
    md_three: "Як ми вирішуємо",
    md_three_body: "Рішення записуються з причиною; відкриті питання мають типове значення, що діє до відповіді.",
    intro: "Одним рядком",
};

const RU: Words = Words {
    overview: "Обзор",
    brand: "Бренд",
    decisions: "Решения",
    questions: "Открытые вопросы",
    title_suffix: "обзор",
    tagline: "Одна страница о том, что это.",
    d_title: "Держать обзор в git",
    d_text: "Обзор собирается из источников в этом репозитории и коммитится вместе с ними.",
    d_why: "Один офлайн-файл, который соответствует коду.",
    q_text: "Для кого эта страница?",
    q_default: "Для тех, кто присоединяется к проекту.",
    md_one: "Что это",
    md_one_body: "Несколькими предложениями скажите, что делает проект и для кого он.",
    md_two: "Бренд",
    md_two_body: "Название, логотип и цвета или где лежит набор бренда.",
    md_three: "Как мы решаем",
    md_three_body: "Решения записываются с причиной; открытые вопросы имеют значение по умолчанию, которое действует до ответа.",
    intro: "Одной строкой",
};

const fn words(code: &str) -> &'static Words {
    match code.as_bytes() {
        b"uk" => &UK,
        b"ru" => &RU,
        _ => &EN,
    }
}

/// A double-quoted YAML scalar.
fn q(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_default()
}

/// The source file of language `code` (`OVERVIEW.md` for the first language, `OVERVIEW.<code>.md` for the others).
fn source_name(index: usize, code: &str) -> String {
    if index == 0 {
        "OVERVIEW.md".to_owned()
    } else {
        format!("OVERVIEW.{code}.md")
    }
}

/// The files of a new page folder: `(relative path, content)`, `overview.yaml` first.
///
/// `langs` are language codes from [`INIT_LANGUAGES`] (the first is the page default); `name` is the product name.
///
/// # Errors
///
/// A message when `name` is empty, `langs` is empty or repeats a code, or a code is not one of [`INIT_LANGUAGES`].
pub fn scaffold(name: &str, langs: &[String]) -> Result<Vec<(String, String)>, String> {
    if name.trim().is_empty() {
        return Err("the name is empty (pass --name)".to_owned());
    }
    if langs.is_empty() {
        return Err("no language given (--lang en,uk)".to_owned());
    }
    for (i, code) in langs.iter().enumerate() {
        if !INIT_LANGUAGES.contains(&code.as_str()) {
            return Err(format!(
                "language {code} is not one folio init writes ({}); add it to overview.yaml by hand",
                INIT_LANGUAGES.join(", ")
            ));
        }
        if langs[..i].contains(code) {
            return Err(format!("language {code} is given twice"));
        }
    }
    let each = |f: &dyn Fn(&Words) -> String| -> String {
        let parts: Vec<String> = langs.iter().map(|c| format!("{c}: {}", f(words(c)))).collect();
        format!("{{{}}}", parts.join(", "))
    };
    let mut yaml = String::new();
    let _ = writeln!(
        yaml,
        "# Page folder made by `folio init`. Edit the texts, then `folio build --reproducible .` and `folio check .`.\n\
         # Every key and block: `folio schema --markdown`.\n\
         name: {}\nlanguages:",
        q(name)
    );
    for code in langs {
        let (_, label, own) = LANGUAGES
            .iter()
            .find(|(c, _, _)| c == code)
            .copied()
            .unwrap_or(("", "", ""));
        let _ = writeln!(yaml, "  - {{code: {code}, label: {label}, name: {}}}", q(own));
    }
    let _ = writeln!(yaml, "title: {}", each(&|w| q(&format!("{name}: {}", w.title_suffix))));
    let _ = writeln!(yaml, "tagline: {}", each(&|w| q(w.tagline)));
    let sources: Vec<String> = langs
        .iter()
        .enumerate()
        .map(|(i, c)| format!("{c}: {}", source_name(i, c)))
        .collect();
    let _ = writeln!(yaml, "sources: {{{}}}\ntabs:", sources.join(", "));
    let _ = writeln!(
        yaml,
        "  - id: overview\n    icon: info\n    label: {}\n    blocks:\n      - lang_split:\n          - intro: {}\n          - section: {{n: 1, level: 3}}",
        each(&|w| q(w.overview)),
        each(&|w| q(w.intro)),
    );
    let _ = writeln!(
        yaml,
        "  - id: brand\n    icon: palette\n    label: {}\n    blocks:\n      - lang_split:\n          - section: {{n: 2, level: 3}}",
        each(&|w| q(w.brand)),
    );
    let _ = writeln!(
        yaml,
        "  - id: decisions\n    icon: list\n    label: {}\n    blocks:\n      - lang_split:\n          - section: {{n: 3, level: 3}}\n      - decisions:\n          - id: D-1\n            status: accepted\n            date: \"2026-01\"\n            title: {}\n            text: {}\n            why: {}",
        each(&|w| q(w.decisions)),
        each(&|w| q(w.d_title)),
        each(&|w| q(w.d_text)),
        each(&|w| q(w.d_why)),
    );
    let _ = writeln!(
        yaml,
        "  - id: questions\n    icon: help\n    label: {}\n    blocks:\n      - questions:\n          - id: Q-1\n            status: open\n            text: {}\n            default: {}",
        each(&|w| q(w.questions)),
        each(&|w| q(w.q_text)),
        each(&|w| q(w.q_default)),
    );
    let mut files = vec![("overview.yaml".to_owned(), yaml)];
    for (i, code) in langs.iter().enumerate() {
        let w = words(code);
        let md = format!(
            "# {name}\n\n{}\n\n## 1. {}\n\n{}\n\n## 2. {}\n\n{}\n\n## 3. {}\n\n{}\n",
            w.tagline, w.md_one, w.md_one_body, w.md_two, w.md_two_body, w.md_three, w.md_three_body
        );
        files.push((source_name(i, code), md));
    }
    Ok(files)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "test code: a panic is the failure report")]

    use super::*;

    #[test]
    fn writes_one_source_per_language() {
        let files = scaffold("Demo", &["en".into(), "uk".into()]).unwrap();
        let names: Vec<&str> = files.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, ["overview.yaml", "OVERVIEW.md", "OVERVIEW.uk.md"]);
    }

    #[test]
    fn refuses_bad_input() {
        assert!(scaffold("", &["en".into()]).is_err());
        assert!(scaffold("Demo", &[]).is_err());
        assert!(scaffold("Demo", &["xx".into()]).is_err());
        assert!(scaffold("Demo", &["en".into(), "en".into()]).is_err());
    }

    #[test]
    fn a_name_with_quotes_stays_one_yaml_scalar() {
        let files = scaffold("A \"b\": c", &["en".into()]).unwrap();
        assert!(files[0].1.contains(r#"name: "A \"b\": c""#));
    }
}
