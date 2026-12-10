//! Maps of this game that the original GRF tables do not list.

use std::collections::HashMap;

pub const TANTHU: &str = "tanthu";
pub const TANTHU_DISPLAY_NAME: &str = "Tân Thủ Thôn";
pub const TANTHU_BGM_SOURCE: &str = "payon";

pub fn alias_builtin_bgm(table: &mut HashMap<String, String>) {
    if let Some(track) = table.get(&format!("{TANTHU_BGM_SOURCE}.rsw")).cloned() {
        table.entry(format!("{TANTHU}.rsw")).or_insert(track);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bgm_table_aliases_tanthu_to_payon() {
        let aliased = |lines: &str| {
            let mut table = crate::sound::bgm_table::parse_mp3_name_table(lines);
            alias_builtin_bgm(&mut table);
            table
        };

        let borrowed = aliased("payon.rsw#bgm\\\\14.mp3#\n");
        let own = aliased("payon.rsw#bgm\\\\14.mp3#\ntanthu.rsw#bgm\\\\99.mp3#\n");
        let no_source = aliased("prontera.rsw#bgm\\\\08.mp3#\n");

        assert_eq!(
            borrowed.get("tanthu.rsw").map(String::as_str),
            Some("14.mp3")
        );
        assert_eq!(own.get("tanthu.rsw").map(String::as_str), Some("99.mp3"));
        assert_eq!(no_source.get("tanthu.rsw"), None);
    }
}
