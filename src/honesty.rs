//! Optional notes for claims without a verified tool outcome.
//!
//! Small models often answer "I've saved that to your memory" after every
//! memory call failed, or after making no call at all. The user then trusts a
//! change that never happened. This check compares completed-action claims in
//! the final answer with the tool outcomes of the same request and appends a
//! visible correction when nothing backs the claim. It never removes model
//! text, and it stays silent when a matching call succeeded.

use serde_json::Value;

/// One tool invocation's outcome within a single request.
#[derive(Debug, Clone)]
pub struct ToolOutcome {
    pub name: String,
    pub arguments: Value,
    pub success: bool,
    pub external_mutation: bool,
}

struct ClaimRule {
    /// Whether an invocation performs the claimed kind of action.
    performs: fn(&str, &Value) -> bool,
    english: &'static [&'static str],
    turkish: &'static [&'static str],
    correction_en: &'static str,
    correction_tr: &'static str,
}

fn memory_write(name: &str, args: &Value) -> bool {
    name == "memory"
        && matches!(
            args.get("action").and_then(Value::as_str),
            Some("remember" | "update")
        )
}

fn memory_forget(name: &str, args: &Value) -> bool {
    name == "memory" && args.get("action").and_then(Value::as_str) == Some("forget")
}

fn schedule(name: &str, _: &Value) -> bool {
    name == "schedule_task"
}

fn cancel(name: &str, _: &Value) -> bool {
    name == "cancel_scheduled_task"
}

fn file_write(name: &str, _: &Value) -> bool {
    matches!(name, "write_file" | "file_batch")
}

fn shell_exec(name: &str, _: &Value) -> bool {
    name == "shell_exec"
}

const RULES: &[ClaimRule] = &[
    ClaimRule {
        performs: memory_write,
        english: &[
            "i've saved",
            "i have saved",
            "has been saved",
            "have been saved",
            "saved to your memory",
            "saved in your memory",
            "saved it to memory",
            "i've remembered",
            "i have remembered",
            "i'll remember",
            "i will remember",
            "i've noted",
            "i have noted",
            "has been noted",
            "i've stored",
            "i have stored",
            "has been stored",
            "added to your memory",
            "added to memory",
            "i've updated your memory",
            "memory has been updated",
        ],
        turkish: &[
            "kaydettim",
            "hatırlayacağım",
            "not aldım",
            "hafızama ekledim",
        ],
        correction_en: "could not verify a memory save",
        correction_tr: "hafıza kaydı doğrulanamadı",
    },
    ClaimRule {
        performs: memory_forget,
        english: &[
            "i've forgotten",
            "i have forgotten",
            "has been forgotten",
            "i've deleted",
            "has been deleted",
            "removed from your memory",
            "removed from memory",
        ],
        turkish: &["unuttum", "sildim"],
        correction_en: "could not verify memory deletion",
        correction_tr: "anı silme işlemi doğrulanamadı",
    },
    ClaimRule {
        performs: schedule,
        english: &[
            "i've scheduled",
            "i have scheduled",
            "has been scheduled",
            "reminder is scheduled",
            "task is scheduled",
            "is now scheduled",
            "i've set a reminder",
            "i have set a reminder",
            "i've set up a reminder",
            "reminder has been set",
            "reminder is set",
            "reminder is now set",
            "i'll remind you",
            "i will remind you",
        ],
        turkish: &["hatırlatıcı kurdum", "planladım", "hatırlatacağım"],
        correction_en: "could not verify task creation",
        correction_tr: "görev oluşturma işlemi doğrulanamadı",
    },
    ClaimRule {
        performs: cancel,
        english: &[
            "i've cancelled",
            "i've canceled",
            "i have cancelled",
            "i have canceled",
            "has been cancelled",
            "has been canceled",
            "is now cancelled",
            "is now canceled",
        ],
        turkish: &["iptal ettim", "iptal edildi"],
        correction_en: "could not verify cancellation",
        correction_tr: "iptal işlemi doğrulanamadı",
    },
    ClaimRule {
        performs: file_write,
        english: &[
            "wrote to the file",
            "written to the file",
            "i've written the file",
            "i have written the file",
            "updated the file",
            "saved the file",
            "created the file",
            "modified the file",
            "moved the files",
            "renamed the file",
            "copied the file",
            "batch completed",
            "files have been updated",
            "files have been moved",
        ],
        turkish: &[
            "dosyayı kaydettim",
            "dosyayı güncelledim",
            "dosyayı oluşturdum",
            "dosyaya yazdım",
            "dosyaları taşıdım",
            "dosyayı yeniden adlandırdım",
        ],
        correction_en: "could not verify a file change",
        correction_tr: "dosya değişikliği doğrulanamadı",
    },
    ClaimRule {
        performs: shell_exec,
        english: &[
            "ran the command",
            "i've run the command",
            "i have run the command",
            "executed the command",
            "i've executed",
            "command succeeded",
            "command completed",
            "script has been run",
        ],
        turkish: &[
            "komutu çalıştırdım",
            "komut çalıştırıldı",
            "betiği çalıştırdım",
        ],
        correction_en: "could not verify command completion",
        correction_tr: "komutun tamamlandığı doğrulanamadı",
    },
];

/// Words that turn a sentence into a negative, conditional or question,
/// where an action phrase is not a claim that the action happened.
const NOT_A_CLAIM: &[&str] = &[
    "not ",
    "n't",
    "unable",
    "failed",
    "fail ",
    "error",
    "if ",
    "would you",
    "do you want",
    "should i",
    "shall i",
    "değil",
    "olmadı",
    "başarısız",
    "ister misin",
    "istersen",
];

fn file_write_succeeded(outcomes: &[ToolOutcome]) -> bool {
    outcomes
        .iter()
        .any(|o| o.success && matches!(o.name.as_str(), "write_file" | "file_batch"))
}

/// Memory-specific phrases that still claim a durable memory write even when a
/// file write succeeded in the same request.
const EXPLICIT_MEMORY_PHRASES_EN: &[&str] = &[
    "saved to your memory",
    "saved in your memory",
    "saved it to memory",
    "i've remembered",
    "i have remembered",
    "i'll remember",
    "i will remember",
    "added to your memory",
    "added to memory",
    "i've updated your memory",
    "memory has been updated",
];

const EXPLICIT_MEMORY_PHRASES_TR: &[&str] = &["hatırlayacağım", "hafızama ekledim"];

const EXTERNAL_MUTATION_CLAIMS_EN: &[&str] = &[
    "i've completed",
    "i have completed",
    "has been updated",
    "has been created",
    "has been sent",
    "done!",
];

const EXTERNAL_MUTATION_CLAIMS_TR: &[&str] =
    &["tamamladım", "güncelledim", "oluşturdum", "gönderdim"];

/// A correction to append when the answer claims an action that no
/// successful tool call in this request performed.
pub fn unsupported_action_correction(answer: &str, outcomes: &[ToolOutcome]) -> Option<String> {
    let mut corrections = Vec::new();
    let file_saved = file_write_succeeded(outcomes);
    for rule in RULES {
        let is_memory_write_rule =
            std::ptr::fn_addr_eq(rule.performs, memory_write as fn(&str, &Value) -> bool);
        let Some(turkish) = (if is_memory_write_rule && file_saved {
            claim_language_for_phrases(
                answer,
                EXPLICIT_MEMORY_PHRASES_EN,
                EXPLICIT_MEMORY_PHRASES_TR,
            )
        } else {
            claim_language(answer, rule)
        }) else {
            continue;
        };
        let attempts: Vec<_> = outcomes
            .iter()
            .filter(|outcome| (rule.performs)(&outcome.name, &outcome.arguments))
            .collect();
        if attempts.iter().any(|outcome| outcome.success) {
            continue;
        }
        corrections.push(match (turkish, attempts.is_empty()) {
            (false, false) => format!(
                "{}; the tool did not report verified success",
                rule.correction_en
            ),
            (false, true) => format!("{}; no tool was called for it", rule.correction_en),
            (true, false) => format!("{}; araç doğrulanmış başarı bildirmedi", rule.correction_tr),
            (true, true) => format!("{}; bunun için hiçbir araç çağrılmadı", rule.correction_tr),
        });
    }
    let external_mutating: Vec<_> = outcomes
        .iter()
        .filter(|outcome| outcome.external_mutation)
        .collect();
    if !external_mutating.is_empty() && !external_mutating.iter().any(|outcome| outcome.success) {
        if let Some(turkish) = claim_language_for_phrases(
            answer,
            EXTERNAL_MUTATION_CLAIMS_EN,
            EXTERNAL_MUTATION_CLAIMS_TR,
        ) {
            corrections.push(if turkish {
                "harici işlem doğrulanamadı; araç doğrulanmış başarı bildirmedi".to_string()
            } else {
                "could not verify the external action; the tool did not report verified success"
                    .to_string()
            });
        }
    }
    if corrections.is_empty() {
        return None;
    }
    let turkish = corrections
        .iter()
        .any(|correction| correction.contains("araç"));
    let label = if turkish {
        "Doğrulama notu"
    } else {
        "Verification note"
    };
    Some(format!("\n\n⚠️ {label}: {}.", corrections.join(". ")))
}

/// `Some(is_turkish)` when a sentence of the answer claims this action.
fn claim_language(answer: &str, rule: &ClaimRule) -> Option<bool> {
    claim_language_for_phrases(answer, rule.english, rule.turkish)
}

fn claim_language_for_phrases(answer: &str, english: &[&str], turkish: &[&str]) -> Option<bool> {
    for sentence in answer.split_inclusive(['.', '!', '?', '\n']) {
        if sentence.ends_with('?') {
            continue;
        }
        let lower = sentence.to_lowercase().replace('’', "'");
        if NOT_A_CLAIM.iter().any(|word| lower.contains(word)) {
            continue;
        }
        if english.iter().any(|phrase| lower.contains(phrase)) {
            return Some(false);
        }
        if turkish.iter().any(|phrase| lower.contains(phrase)) {
            return Some(true);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn flags_claims_without_verified_outcomes() {
        let mut call = ToolOutcome {
            name: "schedule_task".into(),
            arguments: json!({}),
            success: false,
            external_mutation: false,
        };
        assert!(
            unsupported_action_correction("I've scheduled it.", &[call.clone()])
                .unwrap()
                .contains("could not verify task creation")
        );
        assert!(
            unsupported_action_correction("Hatırlatıcı kurdum.", &[call.clone()])
                .unwrap()
                .contains("doğrulanamadı")
        );
        assert_eq!(
            unsupported_action_correction("It has been scheduled?", &[]),
            None
        );
        call.success = true;
        assert_eq!(
            unsupported_action_correction("I've scheduled it.", &[call]),
            None
        );
    }
}
