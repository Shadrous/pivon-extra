# Pivon Extras

Optional rule packs for [Pivon](https://github.com/Shadrous/pivon). Open **Settings → Extensions → Pivon Extras** and select **Install**. Pivon verifies the download and activates the pack for the current profile. Installed packs work offline and can be switched off from the same screen.

| Pack | Behavior |
|---|---|
| English and Turkish tool routing | Focuses the offered native tool schemas using English and Turkish cues. Unmatched prompts use the default structural list. |
| English and Turkish action notes | Flags recognized completion claims without a matching verified tool outcome. |
| English and Turkish citations | Filters common words during source matching and can localize the appended source label. |
| Turkish weekdays | Accepts Turkish weekday aliases in Compute and adds a localized weekday field. |

Pivon interprets the JSON files through fixed runtime hooks and owns tool execution, approvals, network policy and storage. The packs recover language-specific rules retired in [the multilingual cleanup](https://github.com/Shadrous/pivon/commit/5b56cac). Improvements in model performance require separate measurement.

## Contributing

The `v1/` directory contains the installable rule packs. Changes to a pack need a Pivon catalog update with the new immutable Git revision and SHA-256. A new kind of behavior requires a corresponding host hook. The original Rust implementation remains available in `src/` for reference.

[Apache 2.0](LICENSE-APACHE)
