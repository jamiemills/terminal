# Google ADC Gemini Enterprise Agent Platform Support Plan

Created: 2026-05-26
Last updated: 2026-05-27

## Scope

1. Add Google ADC authorisation for Gemini Enterprise Agent Platform model calls.
2. Support CLI, TUI, and dataset runs.
3. Start with Gemini and Claude models on Gemini Enterprise Agent Platform.
4. Do not add Google Cloud Logging.
5. Do the work on a dedicated git branch.

## Branch

1. Branch: `google-adc-gemini-enterprise-agent-platform-support`.

## Environment Contract

1. Require `GOOGLE_CLOUD_PROJECT`.
2. Require `GOOGLE_CLOUD_LOCATION`.
3. Resolve ADC at runtime only.
4. Do not store Google access tokens, project, or location in app state.
5. Mark Google ADC ready only if env vars exist and ADC token/header fetch succeeds.

## Implementation Steps

1. Add auth dependency and helper.
2. Add combined Google ADC Gemini Enterprise Agent Platform provider with Gemini and Claude routing.
3. Wire the provider through core runtime.
4. Add CLI commands: `run-gemini`, `run-gemini-session`, `run-gemini-eap-claude`, `run-gemini-eap-claude-session`.
5. Add dataset commands: `dataset-run-gemini`, `dataset-run-gemini-eap-claude`.
6. Add one combined TUI account label: `Google ADC`.
7. Add Gemini and Claude model rows under `Google ADC`.
8. Update documentation.
9. Verify with Rust, Python, and terminal UI checks.

## Progress

1. Plan approved by user.
2. Created branch `google-adc-gemini-enterprise-agent-platform-support`.
3. Added `google-cloud-auth` and Tokio runtime dependencies.
4. Implemented `GoogleAdcGeminiEnterpriseAgentPlatformProvider` with runtime ADC token fetching, Gemini Enterprise Agent Platform Gemini streaming, and Gemini Enterprise Agent Platform Claude streaming.
5. Wired `ProviderBackend::GoogleAdc` through the core runtime.
6. Added CLI commands `run-gemini`, `run-gemini-session`, `run-gemini-eap-claude`, and `run-gemini-eap-claude-session`.
7. Added dataset commands `dataset-run-gemini` and `dataset-run-gemini-eap-claude`.
8. Added TUI `Google ADC` account selection and Gemini/Claude model choices.
9. Updated README usage for Google ADC Gemini Enterprise Agent Platform runs.
10. Added offline tests for Google ADC Gemini Enterprise Agent Platform auth/config and provider parsing comparable to OpenAI/Anthropic mock-server tests.
11. Added TUI auth-routing coverage for Google ADC readiness without API-key entry or Google secret persistence.
12. Renamed non-protocol old product-name references to `Gemini Enterprise Agent Platform` and renamed the local branch accordingly.
13. Added an ignored live Anthropic smoke test for Google ADC through Gemini Enterprise Agent Platform.
14. Fixed the `global` location endpoint to use `https://aiplatform.googleapis.com` directly.
15. Added support and normal test coverage for the real Anthropic JSON response shape returned by Gemini Enterprise Agent Platform.

## Verification Log

1. `cargo check -p browser-use-providers -p browser-use-core` passed on 2026-05-27.
2. `cargo check -p browser-use-cli` passed on 2026-05-27.
3. `cargo check -p browser-use-tui` passed on 2026-05-27.
4. `scripts/verify-terminal-ui.sh` passed on 2026-05-27.
5. Inspected `/tmp/but-design-loop`, including deterministic `model.txt` and `account.txt` dumps plus real-terminal smoke captures for model and auth panels.
6. `cargo test -p browser-use-providers -p browser-use-tui` passed on 2026-05-27 after adding the Google ADC test coverage.
7. `scripts/verify-terminal-ui.sh` passed again on 2026-05-27 after adding the Google ADC test coverage.
8. `cargo test -p browser-use-providers -p browser-use-core -p browser-use-cli -p browser-use-tui` passed on 2026-05-27 after the Gemini Enterprise Agent Platform rename.
9. `scripts/verify-terminal-ui.sh` passed again on 2026-05-27 after the Gemini Enterprise Agent Platform rename.
10. `cargo test -p browser-use-providers live_google_adc_gemini_enterprise_claude_smoke -- --ignored --nocapture` passed on 2026-05-27 against the real Anthropic model path.
11. `cargo test -p browser-use-providers` passed on 2026-05-27 after adding JSON response parsing coverage.
12. `scripts/verify-terminal-ui.sh` passed on 2026-05-27 after the live-test-driven provider fix.
