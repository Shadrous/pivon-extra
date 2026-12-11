//! Optional, in-process modules. The host owns configuration and tool policy.

pub mod citations;
pub mod honesty;
pub mod routing;
pub mod turkish_dates;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Module {
    EnTrToolRouting,
    EnTrActionNotes,
    EnTrCitations,
    TurkishDates,
}

pub struct ModuleInfo {
    pub module: Module,
    pub name: &'static str,
    pub description: &'static str,
}

impl Module {
    pub fn id(self) -> &'static str {
        match self {
            Self::EnTrToolRouting => "en-tr-tool-routing",
            Self::EnTrActionNotes => "en-tr-action-notes",
            Self::EnTrCitations => "en-tr-citations",
            Self::TurkishDates => "turkish-dates",
        }
    }
}

pub const MODULES: &[ModuleInfo] = &[
    ModuleInfo {
        module: Module::EnTrToolRouting,
        name: "English and Turkish tool routing",
        description: "Focuses tool schemas on groups matched by English and Turkish cues.",
    },
    ModuleInfo {
        module: Module::EnTrActionNotes,
        name: "English and Turkish action notes",
        description: "Flags familiar completion claims that lack a verified tool result.",
    },
    ModuleInfo {
        module: Module::EnTrCitations,
        name: "English and Turkish citation cues",
        description: "Excludes common words when matching sources and can label them Kaynaklar.",
    },
    ModuleInfo {
        module: Module::TurkishDates,
        name: "Turkish weekdays",
        description:
            "Accepts Turkish weekday names in Compute and returns a Turkish weekday label.",
    },
];
