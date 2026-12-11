//! Historical English and Turkish cues used as an optional ordering hint.

struct ToolGroup {
    tools: &'static [&'static str],
    cues: &'static [&'static str],
}

const GROUPS: &[ToolGroup] = &[
    ToolGroup {
        tools: &[
            "read_file",
            "write_file",
            "list_dir",
            "ripgrep_search",
            "file_batch",
        ],
        cues: &[
            "file",
            "folder",
            "directory",
            "document",
            "readme",
            "log",
            "grep",
            "code",
            "repo",
            "project",
            "source",
            "save as",
            "write to",
            "open ",
            "read ",
            "copy ",
            "move ",
            "rename ",
            "organize",
            "archive",
            "contents",
            "dosya",
            "klasör",
            "belge",
            "dizin",
            "kod",
        ],
    },
    ToolGroup {
        tools: &["shell_exec"],
        cues: &[
            "shell",
            "terminal",
            "command",
            "run ",
            "execute",
            "script",
            "install",
            "process",
            "kill ",
            "git ",
            "brew",
            "npm",
            "pip ",
            "cargo",
            "disk space",
            "uptime",
            "ping ",
            "çalıştır",
            "komut",
            "kur ",
            "yükle",
        ],
    },
    ToolGroup {
        tools: &[
            "schedule_task",
            "list_scheduled_tasks",
            "cancel_scheduled_task",
        ],
        cues: &[
            "remind",
            "schedule",
            "every ",
            "daily",
            "weekly",
            "monthly",
            "tomorrow",
            "tonight",
            "o'clock",
            "task",
            "cancel",
            "alarm",
            "timer",
            "later",
            "appointment",
            "at noon",
            "in the morning",
            "in the evening",
            "hatırlat",
            "planla",
            "görev",
            "iptal",
            "her gün",
            "yarın",
            "saat ",
            "randevu",
        ],
    },
    ToolGroup {
        tools: &["hardware_diagnostics"],
        cues: &[
            "gpu",
            "vram",
            "cpu",
            "ram",
            "hardware",
            "temperature",
            "fan",
            "battery",
            "disk",
            "performance",
            "slow",
            "system",
            "computer",
            "laptop",
            "memory usage",
            "utiliz",
            "donanım",
            "ekran kartı",
            "işlemci",
            "bellek",
            "sıcaklık",
            "bilgisayar",
        ],
    },
    ToolGroup {
        tools: &["read_skills", "find_skills", "install_skill"],
        cues: &[
            "skill",
            "plugin",
            "extension",
            "install",
            "yetenek",
            "eklenti",
        ],
    },
    ToolGroup {
        tools: &["compute"],
        cues: &[
            "calculate",
            "compute",
            "sum",
            "total",
            "average",
            "percent",
            "%",
            "tax",
            "vat",
            "kdv",
            "tco",
            "csv",
            "table",
            "invoice",
            "fatura",
            "hesapla",
            "toplam",
            "ortalama",
            "yüzde",
            "weekday",
            "business day",
            "timezone",
            "next monday",
            "next tuesday",
            "next wednesday",
            "next thursday",
            "next friday",
            "next saturday",
            "next sunday",
            "coming friday",
            "iş günü",
            "hangi gün",
            "saat dilimi",
            "pazartesi",
            "salı",
            "çarşamba",
            "perşembe",
            "cuma",
            "cumartesi",
            "pazar",
            "tarih",
        ],
    },
];

/// Keep the matched native tool groups. Core tools, tools outside the
/// historical groups (including MCP), and the relative order are preserved.
/// No group match leaves the full list intact.
pub fn focus(prompt: &str, tools: &mut Vec<String>) {
    let prompt = prompt.to_lowercase();
    let matched: Vec<_> = GROUPS
        .iter()
        .filter(|group| group.cues.iter().any(|cue| prompt.contains(cue)))
        .collect();
    if !matched.iter().any(|group| {
        tools
            .iter()
            .any(|tool| group.tools.contains(&tool.as_str()))
    }) {
        return;
    }
    tools.retain(|tool| {
        let name = tool.as_str();
        !GROUPS.iter().any(|group| group.tools.contains(&name))
            || matched.iter().any(|group| group.tools.contains(&name))
            || name == "compute"
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn focuses_matching_groups_and_preserves_core_and_external_tools() {
        let mut tools = [
            "search",
            "shell_exec",
            "compute",
            "calendar_mcp",
            "read_result",
        ]
        .map(String::from)
        .to_vec();
        focus("Toplam KDV hesapla", &mut tools);
        assert_eq!(tools, ["search", "compute", "calendar_mcp", "read_result"]);
    }

    #[test]
    fn unrecognized_request_keeps_every_available_tool() {
        let mut tools = ["read_file", "compute", "schedule_task"]
            .map(String::from)
            .to_vec();
        let original = tools.clone();
        focus("東京の天気", &mut tools);
        assert_eq!(tools, original);
    }
}
