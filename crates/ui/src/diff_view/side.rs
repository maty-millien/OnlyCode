use project::FileDiff;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Side {
    Old,
    New,
}

impl Side {
    pub fn name(self) -> &'static str {
        match self {
            Self::Old => "old",
            Self::New => "new",
        }
    }

    pub fn source(self, diff: &FileDiff) -> &[String] {
        match self {
            Self::Old => &diff.old,
            Self::New => &diff.new,
        }
    }
}
