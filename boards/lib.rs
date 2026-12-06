//! The board config of every servo board revision the firmware builds for,
//! `<board>/<revision>.toml`, as text: the images, the simulator and the
//! tests read the same files. osc-board-spec reads them.

/// One board revision's board config.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoardFile {
    /// The board repository's name, `[board] name`.
    pub board: &'static str,
    /// The board revision, `[board] revision`.
    pub revision: &'static str,
    /// The file's name, `<revision>.toml`.
    pub file: &'static str,
    /// The path under this crate, `<board>/<revision>.toml`.
    pub path: &'static str,
    /// The file's text.
    pub text: &'static str,
}

macro_rules! board_files {
    ($(($board:literal, $revision:literal)),* $(,)?) => {
        /// Every board config, by board and revision.
        pub const BOARD_FILES: &[BoardFile] = &[$(BoardFile {
            board: $board,
            revision: $revision,
            file: concat!($revision, ".toml"),
            path: concat!($board, "/", $revision, ".toml"),
            text: include_str!(concat!($board, "/", $revision, ".toml")),
        }),*];
    };
}

board_files![
    ("osc-dev-v006", "2A"),
    ("osc-dev-v006", "3A"),
    ("osc-sg90-v006", "1A"),
];

/// The board config of `board` at `revision`.
pub fn find(board: &str, revision: &str) -> Option<&'static BoardFile> {
    BOARD_FILES
        .iter()
        .find(|f| f.board == board && f.revision == revision)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file in a board's folder that the list misses would build no image.
    #[test]
    fn the_list_holds_every_file() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut on_disk = Vec::new();
        for board in std::fs::read_dir(dir).unwrap() {
            let board = board.unwrap();
            if !board.file_type().unwrap().is_dir() {
                continue;
            }
            for file in std::fs::read_dir(board.path()).unwrap() {
                let name = file.unwrap().file_name().into_string().unwrap();
                if name.ends_with(".toml") {
                    on_disk.push(format!("{}/{name}", board.file_name().to_string_lossy()));
                }
            }
        }
        on_disk.sort();
        let mut listed: Vec<String> = BOARD_FILES.iter().map(|f| f.path.to_owned()).collect();
        listed.sort();
        assert_eq!(listed, on_disk);
    }

    #[test]
    fn every_file_states_its_own_board_and_revision() {
        for f in BOARD_FILES {
            let chip = osc_board_spec::chip(f.text, f.file).unwrap_or_else(|e| panic!("{e}"));
            assert_eq!(
                (chip.board.as_str(), chip.revision.as_str()),
                (f.board, f.revision),
                "{}",
                f.path
            );
        }
    }

    #[test]
    fn every_file_writes_its_images_and_its_sim_mirror() {
        for f in BOARD_FILES {
            osc_board_spec::pins(f.text, f.file).unwrap_or_else(|e| panic!("{}: {e}", f.board));
            osc_board_spec::boot_config(f.text, f.file)
                .unwrap_or_else(|e| panic!("{}: {e}", f.board));
            osc_board_spec::sim_mirror(f.text, f.file, "B")
                .unwrap_or_else(|e| panic!("{}: {e}", f.board));
        }
    }

    #[test]
    fn a_board_revision_is_found_by_name() {
        assert_eq!(
            find("osc-dev-v006", "2A").unwrap().path,
            "osc-dev-v006/2A.toml"
        );
        assert!(find("osc-dev-v006", "2B").is_none());
    }
}
