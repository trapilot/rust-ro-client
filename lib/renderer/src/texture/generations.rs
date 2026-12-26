use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) enum MapTexKind {
    World,
    Ground,
}

#[derive(Default)]
pub(crate) struct MapTextureGenerations {
    generation: u32,
    recording: bool,
    tracked: HashMap<(MapTexKind, String), u32>,
}

impl MapTextureGenerations {
    pub(crate) fn begin(&mut self) {
        self.generation += 1;
        self.recording = true;
    }

    pub(crate) fn touch(&mut self, kind: MapTexKind, name: &str, inserted_now: bool) {
        if !self.recording {
            return;
        }
        let key = (kind, name.to_string());
        if inserted_now || self.tracked.contains_key(&key) {
            self.tracked.insert(key, self.generation);
        }
    }

    pub(crate) fn end(&mut self) -> Vec<(MapTexKind, String)> {
        self.recording = false;
        let current = self.generation;
        let mut evicted = Vec::new();
        self.tracked.retain(|key, generation| {
            let stale = *generation + 1 < current;
            if stale {
                evicted.push(key.clone());
            }
            !stale
        });
        evicted
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use MapTexKind::{Ground, World};

    fn load_map(
        gens: &mut MapTextureGenerations,
        names: &[(MapTexKind, &str)],
    ) -> Vec<(MapTexKind, String)> {
        gens.begin();
        for &(kind, name) in names {
            let seen = gens.tracked.contains_key(&(kind, name.to_string()));
            gens.touch(kind, name, !seen);
        }
        let mut evicted = gens.end();
        evicted.sort_by(|a, b| a.1.cmp(&b.1));
        evicted
    }

    #[test]
    fn map_generations_evict_textures_two_maps_old() {
        let mut g = MapTextureGenerations::default();
        assert!(load_map(&mut g, &[(World, "a"), (World, "s")]).is_empty());
        assert!(load_map(&mut g, &[(World, "b"), (World, "s")]).is_empty());
        assert_eq!(
            load_map(&mut g, &[(World, "c")]),
            vec![(World, "a".to_string())]
        );
        assert_eq!(
            load_map(&mut g, &[(World, "d")]),
            vec![(World, "b".to_string()), (World, "s".to_string())]
        );
    }

    #[test]
    fn map_generations_never_evict_untracked() {
        let mut g = MapTextureGenerations::default();
        g.touch(World, "ui", true);
        g.touch(World, "ui", false);
        for map in ["a", "b", "c", "d"] {
            g.begin();
            g.touch(World, "ui", false);
            g.touch(World, map, true);
            let evicted = g.end();
            assert!(!evicted.iter().any(|(_, n)| n == "ui"));
        }
    }

    #[test]
    fn map_generations_revisit_keeps_textures() {
        let mut g = MapTextureGenerations::default();
        load_map(&mut g, &[(World, "a1"), (World, "a2")]);
        load_map(&mut g, &[(World, "b")]);
        let evicted = load_map(&mut g, &[(World, "a1"), (World, "a2")]);
        assert!(evicted.is_empty());
        assert!(g.tracked.contains_key(&(World, "a1".to_string())));
        assert!(g.tracked.contains_key(&(World, "a2".to_string())));
        assert_eq!(
            load_map(&mut g, &[(World, "c")]),
            vec![(World, "b".to_string())]
        );
    }

    #[test]
    fn map_generations_kinds_are_separate() {
        let mut g = MapTextureGenerations::default();
        load_map(&mut g, &[(World, "x")]);
        load_map(&mut g, &[(World, "b")]);
        assert_eq!(
            load_map(&mut g, &[(Ground, "x")]),
            vec![(World, "x".to_string())]
        );
        assert_eq!(
            load_map(&mut g, &[(Ground, "d")]),
            vec![(World, "b".to_string())]
        );
        assert!(g.tracked.contains_key(&(Ground, "x".to_string())));
    }

    #[test]
    fn map_generations_touch_outside_recording_is_noop() {
        let mut g = MapTextureGenerations::default();
        load_map(&mut g, &[(World, "a")]);
        let before = g.tracked[&(World, "a".to_string())];
        g.touch(World, "a", false);
        g.touch(World, "a", true);
        g.touch(World, "new", true);
        assert_eq!(g.tracked[&(World, "a".to_string())], before);
        assert!(!g.tracked.contains_key(&(World, "new".to_string())));
    }
}
