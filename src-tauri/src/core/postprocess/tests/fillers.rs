use crate::core::postprocess::{remove_fillers, remove_fillers_in, FillerContext};

fn assert_kept(texts: &[&str]) {
    for t in texts {
        assert_eq!(remove_fillers(t), *t, "{t}");
    }
}

#[test]
fn lecture_sentence_keeps_meaning_words() {
    assert_eq!(remove_fillers("Ну вот, смотрите, это, как бы, важно."), "Смотрите, это, важно.");
}

#[test]
fn demonstrative_vot_is_kept() {
    assert_kept(&[
        "вот этот тест мы запустим",
        "Вот этот тест мы запустим.",
        "Смотрите, вот так работает градиент.",
        "это вот, смотрите",
    ]);
}

#[test]
fn to_est_and_english_markers_stay() {
    assert_kept(&[
        "то есть это работает",
        "То есть, это работает.",
        "So you know, I mean, we like it.",
        "Well, basically this is it.",
    ]);
}

#[test]
fn hesitations_are_removed_in_both_languages() {
    assert_eq!(remove_fillers("это эээ важно"), "это важно");
    assert_eq!(remove_fillers("Это, э-э, сложный вопрос."), "Это, сложный вопрос.");
    assert_eq!(remove_fillers("Эм, давайте начнём."), "Давайте начнём.");
    assert_eq!(remove_fillers("мы хм посмотрим ммм на график"), "мы посмотрим на график");
    assert_eq!(
        remove_fillers("So, um, we train the model, uh, on GPUs."),
        "So, we train the model, on GPUs."
    );
    assert_eq!(remove_fillers("Uh, the loss, erm, goes down"), "The loss, goes down");
}

#[test]
fn fillers_inside_other_words_are_never_touched() {
    assert_kept(&[
        "вотум доверия",
        "нужно эмоции типаж",
        "Эмма и Ума",
        "ну-ка посмотрим",
        "как-бы так",
        "umbrella, hmmer, errand",
        "кабы знать",
        "5 мм и батарейка АА",
        "а потом",
        "ма-ма",
    ]);
}

#[test]
fn bounded_fillers_need_punctuation_on_both_sides() {
    assert_kept(&["как бы он не упал", "Типа того.", "что-то типа этого", "короче чем раньше"]);
    assert_eq!(remove_fillers("Короче, идём дальше."), "Идём дальше.");
    assert_eq!(remove_fillers("Он, типа, пришёл."), "Он, пришёл.");
    assert_eq!(remove_fillers("Это, так сказать, база."), "Это, база.");
    assert_eq!(remove_fillers("это важно, вот"), "это важно");
}

#[test]
fn raw_unpunctuated_output_loses_only_the_leading_nu() {
    assert_eq!(remove_fillers("ну вот смотрите это как бы важно"), "вот смотрите это как бы важно");
}

#[test]
fn nu_rules() {
    assert_eq!(remove_fillers("Ну, давайте начнём."), "Давайте начнём.");
    assert_kept(&["Ну и что?", "Ну?", "это ну очень важно"]);
    assert_eq!(remove_fillers("Мы закончили. Ну вот."), "Мы закончили.");
    assert_eq!(remove_fillers("Готово. Ну, дальше."), "Готово. Дальше.");
}

#[test]
fn only_word_is_kept() {
    assert_kept(&["Ну.", "эээ", "Ну вот.", "", "  ...  "]);
}

#[test]
fn repeated_words_collapse_conservatively() {
    assert_eq!(remove_fillers("положим на на стол"), "положим на стол");
    assert_eq!(remove_fillers("the the model"), "the model");
    assert_eq!(remove_fillers("и и и дальше"), "и дальше");
    assert_eq!(remove_fillers("на эээ на стол"), "на стол");
    assert_kept(&[
        "да да, конечно",
        "очень очень важно",
        "1 1 2",
        "I know that that works",
        "на, на стол",
    ]);
}

#[test]
fn unchanged_text_is_returned_verbatim() {
    assert_kept(&["  Градиентный спуск ,  шаг за шагом  "]);
}

#[test]
fn multiline_text_keeps_lines() {
    assert_eq!(remove_fillers("Ну, первое.\nЭээ, второе."), "Первое.\nВторое.");
}

#[test]
fn dashes_and_parentheses_left_behind_are_tidied() {
    assert_eq!(remove_fillers("это — ну — важно"), "это — важно");
    assert_eq!(remove_fillers("это (эээ) важно"), "это важно");
}

#[test]
fn technical_text_around_a_removed_word_is_untouched() {
    assert_eq!(
        remove_fillers("Эээ, мы пишем на .NET и правим .env файл"),
        "Мы пишем на .NET и правим .env файл"
    );
    assert_eq!(remove_fillers("вызываем useState() эээ сразу"), "вызываем useState() сразу");
    assert_eq!(remove_fillers("это эээ версия 3 .5"), "это версия 3 .5");
    assert_eq!(remove_fillers("пишем на эээ .NET"), "пишем на .NET");
}

#[test]
fn untouched_lines_keep_their_spacing_and_blank_lines() {
    assert_eq!(remove_fillers("а ( b ) c\n\nэээ, дальше"), "а ( b ) c\n\nдальше");
    assert_eq!(remove_fillers("эээ\n\nТекст"), "Текст");
}

#[test]
fn english_words_like_err_are_kept() {
    assert_eq!(remove_fillers("To err is human, um, really"), "To err is human, really");
    assert_kept(&["He went to the ER yesterday", "er, no", "The UM campus, ЭМ поле"]);
}

#[test]
fn capital_is_handed_only_to_plain_words_of_the_same_script() {
    assert_eq!(remove_fillers("Эээ, iPhone вышел"), "iPhone вышел");
    assert_eq!(remove_fillers("Эээ, npm ставит пакеты"), "npm ставит пакеты");
    assert_eq!(remove_fillers("Ну, x86 сборка"), "x86 сборка");
    assert_eq!(remove_fillers("Эээ, мы начнём"), "Мы начнём");
    assert_eq!(remove_fillers("Um, the model"), "The model");
}

#[test]
fn piece_of_only_fillers_comes_back_empty() {
    let mid = FillerContext { starts_clause: false, ends_clause: false };
    assert_eq!(remove_fillers_in("эээ", mid), "");
    assert_eq!(remove_fillers_in("Ну вот.", FillerContext::WHOLE_TEXT), "");
}

#[test]
fn mid_sentence_piece_keeps_a_leading_nu_or_vot() {
    let mid = FillerContext { starts_clause: false, ends_clause: false };
    assert_eq!(remove_fillers_in("ну очень важно", mid), "ну очень важно");
    assert_eq!(remove_fillers_in("вот этот тест", mid), "вот этот тест");
    assert_eq!(remove_fillers_in("это важно, вот", mid), "это важно, вот");
    assert_eq!(remove_fillers_in("это важно, вот.", mid), "это важно.");
    assert_eq!(remove_fillers_in("эээ очень важно", mid), "очень важно");
}
