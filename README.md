# Pivon Extras

Optional in-process Rust modules for [Pivon](https://github.com/Shadrous/pivon). Activate individual modules in **Settings → Extensions → Pivon Extras**. A new profile starts with all extras off. Activating a module requires no network request or process launch.

| Module | Behavior |
|---|---|
| English and Turkish tool routing | Selects native tool groups using historical English and Turkish cues. Core tools, compute, gated result lookup and external tools stay available when offered by the host. Requests without matching cues get the full structural tool set. |
| English and Turkish action notes | Flags recognized completion claims when the current turn has no matching verified result. Treat the note as a heuristic and inspect the tool trace. |
| English and Turkish citation cues | Excludes common words from the citation addendum’s lexical matching and localizes the source label when the historical Turkish character cue matches. |
| Turkish weekdays | Accepts Turkish names and abbreviations in `compute` date operations and adds an optional `weekday_tr` to calendar results. ISO weekday numbering and calendar rules stay the same. |

The modules recover language-specific logic from Pivon commit [`5b56cac`](https://github.com/Shadrous/pivon/commit/5b56cac). The host still owns permission checks, the storage boundary, model requests and tool execution. Historical keyword-based approval shortcuts are outside this extension API. No measured improvement is claimed for the adapted modules.

## Add a module

Keep the implementation in its own `src/` module, add a stable `Module` ID and UI metadata, and test it independently with `cargo test --locked`. Pivon pins this repository to a reviewed revision and maps modules to explicit runtime hooks. Profile configuration uses stable string IDs so unknown IDs can survive round trips. A new module needs a host integration and an updated Pivon build.

[Apache 2.0](LICENSE-APACHE)
