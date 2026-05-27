use browser_use_core::ProviderBackend;
use clap::ValueEnum;

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub(crate) enum AgentBackend {
    Codex,
    Openai,
    Anthropic,
    GoogleAdc,
    Openrouter,
    Deepseek,
    Fake,
    None,
}

impl AgentBackend {
    pub(crate) fn as_setting(self) -> &'static str {
        match self {
            Self::Codex => "codex",
            Self::Openai => "openai",
            Self::Anthropic => "anthropic",
            Self::GoogleAdc => "google-adc",
            Self::Openrouter => "openrouter",
            Self::Deepseek => "deepseek",
            Self::Fake => "fake",
            Self::None => "none",
        }
    }

    pub(crate) fn from_setting(value: &str) -> Option<Self> {
        match value {
            "codex" => Some(Self::Codex),
            "openai" => Some(Self::Openai),
            "anthropic" => Some(Self::Anthropic),
            "google-adc" => Some(Self::GoogleAdc),
            "openrouter" => Some(Self::Openrouter),
            "deepseek" => Some(Self::Deepseek),
            "fake" => Some(Self::Fake),
            "none" => Some(Self::None),
            _ => None,
        }
    }
}

impl From<AgentBackend> for ProviderBackend {
    fn from(value: AgentBackend) -> Self {
        match value {
            AgentBackend::Codex => Self::Codex,
            AgentBackend::Openai => Self::Openai,
            AgentBackend::Anthropic => Self::Anthropic,
            AgentBackend::GoogleAdc => Self::GoogleAdc,
            AgentBackend::Openrouter => Self::Openrouter,
            AgentBackend::Deepseek => Self::Deepseek,
            AgentBackend::Fake => Self::Fake,
            AgentBackend::None => Self::None,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct ModelChoice {
    pub(crate) display: &'static str,
    pub(crate) account: &'static str,
    pub(crate) backend: AgentBackend,
    pub(crate) provider_model: &'static str,
    pub(crate) descriptor: &'static str,
    pub(crate) section: ModelSection,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ModelSection {
    Recommended,
    BringYourOwnKey,
    GoogleAdc,
    Openrouter,
    Deepseek,
}

impl ModelSection {
    pub(crate) fn heading(self) -> &'static str {
        match self {
            Self::Recommended => "recommended",
            Self::BringYourOwnKey => "bring your own key",
            Self::GoogleAdc => "google adc",
            Self::Openrouter => "openrouter",
            Self::Deepseek => "deepseek",
        }
    }
}

pub(crate) const MODEL_SECTION_ORDER: [ModelSection; 5] = [
    ModelSection::Recommended,
    ModelSection::BringYourOwnKey,
    ModelSection::GoogleAdc,
    ModelSection::Openrouter,
    ModelSection::Deepseek,
];

pub(crate) const ACCOUNT_CODEX: &str = "Codex login";
pub(crate) const ACCOUNT_CLAUDE_CODE: &str = "Claude Code subscription";
pub(crate) const ACCOUNT_CLAUDE_CODE_LEGACY: &str = "Claude Code login";
pub(crate) const ACCOUNT_OPENAI: &str = "OpenAI API key";
pub(crate) const ACCOUNT_ANTHROPIC: &str = "Anthropic API key";
pub(crate) const ACCOUNT_GOOGLE_ADC: &str = "Google ADC";
pub(crate) const ACCOUNT_OPENROUTER: &str = "OpenRouter API key";
pub(crate) const ACCOUNT_DEEPSEEK: &str = "DeepSeek API key";

pub(crate) const ACCOUNT_CHOICES: [&str; 6] = [
    ACCOUNT_CODEX,
    ACCOUNT_OPENAI,
    ACCOUNT_ANTHROPIC,
    ACCOUNT_GOOGLE_ADC,
    ACCOUNT_OPENROUTER,
    ACCOUNT_DEEPSEEK,
];

pub(crate) const BROWSER_USE_CLOUD: &str = "Browser Use cloud";
pub(crate) const BROWSER_USE_CLOUD_API_KEY_SETTING: &str = "auth.browser_use_cloud.api_key";
pub(crate) const BROWSER_USE_CLOUD_API_KEY_ENV: &str = "BROWSER_USE_API_KEY";
pub(crate) const BROWSER_LOCAL_CHROME: &str = "Local Chrome";
pub(crate) const BROWSER_CHOICES: [&str; 3] =
    [BROWSER_LOCAL_CHROME, BROWSER_USE_CLOUD, "Headless Chromium"];

pub(crate) fn browser_use_cloud_env_key_present() -> bool {
    std::env::var(BROWSER_USE_CLOUD_API_KEY_ENV).is_ok_and(|value| !value.trim().is_empty())
}

pub(crate) fn is_claude_code_account(account: &str) -> bool {
    account == ACCOUNT_CLAUDE_CODE || account == ACCOUNT_CLAUDE_CODE_LEGACY
}

pub(crate) fn is_google_adc_account(account: &str) -> bool {
    account == ACCOUNT_GOOGLE_ADC
}

pub(crate) const MODEL_CHOICES: [ModelChoice; 12] = [
    ModelChoice {
        display: "GPT-5.5",
        account: ACCOUNT_CODEX,
        backend: AgentBackend::Codex,
        provider_model: "gpt-5.5",
        descriptor: "best default",
        section: ModelSection::Recommended,
    },
    ModelChoice {
        display: "Claude Sonnet 4.6",
        account: ACCOUNT_CLAUDE_CODE,
        backend: AgentBackend::Anthropic,
        provider_model: "claude-sonnet-4-6",
        descriptor: "good browser agent",
        section: ModelSection::Recommended,
    },
    ModelChoice {
        display: "Claude Opus 4.7",
        account: ACCOUNT_CLAUDE_CODE,
        backend: AgentBackend::Anthropic,
        provider_model: "claude-opus-4-7",
        descriptor: "latest, strongest",
        section: ModelSection::Recommended,
    },
    ModelChoice {
        display: "GPT-5.5",
        account: ACCOUNT_OPENAI,
        backend: AgentBackend::Openai,
        provider_model: "gpt-5.5",
        descriptor: "needs key",
        section: ModelSection::BringYourOwnKey,
    },
    ModelChoice {
        display: "Claude Sonnet 4.6",
        account: ACCOUNT_ANTHROPIC,
        backend: AgentBackend::Anthropic,
        provider_model: "claude-sonnet-4-6",
        descriptor: "needs key",
        section: ModelSection::BringYourOwnKey,
    },
    ModelChoice {
        display: "Claude Opus 4.7",
        account: ACCOUNT_ANTHROPIC,
        backend: AgentBackend::Anthropic,
        provider_model: "claude-opus-4-7",
        descriptor: "needs key",
        section: ModelSection::BringYourOwnKey,
    },
    ModelChoice {
        display: "Gemini 3.5 Flash",
        account: ACCOUNT_GOOGLE_ADC,
        backend: AgentBackend::GoogleAdc,
        provider_model: "gemini-3.5-flash",
        descriptor: "Gemini Enterprise",
        section: ModelSection::GoogleAdc,
    },
    ModelChoice {
        display: "Claude Sonnet 4.6",
        account: ACCOUNT_GOOGLE_ADC,
        backend: AgentBackend::GoogleAdc,
        provider_model: "claude-sonnet-4-6",
        descriptor: "Gemini Enterprise",
        section: ModelSection::GoogleAdc,
    },
    ModelChoice {
        display: "Qwen3.6 Plus",
        account: ACCOUNT_OPENROUTER,
        backend: AgentBackend::Openrouter,
        provider_model: "qwen/qwen3.6-plus",
        descriptor: "needs key",
        section: ModelSection::Openrouter,
    },
    ModelChoice {
        display: "Kimi K2.5",
        account: ACCOUNT_OPENROUTER,
        backend: AgentBackend::Openrouter,
        provider_model: "moonshotai/kimi-k2.5",
        descriptor: "vision + tools",
        section: ModelSection::Openrouter,
    },
    ModelChoice {
        display: "DeepSeek V4 Pro",
        account: ACCOUNT_OPENROUTER,
        backend: AgentBackend::Openrouter,
        provider_model: "deepseek/deepseek-v4-pro",
        descriptor: "needs key",
        section: ModelSection::Openrouter,
    },
    ModelChoice {
        display: "DeepSeek V4 Pro",
        account: ACCOUNT_DEEPSEEK,
        backend: AgentBackend::Deepseek,
        provider_model: "deepseek-v4-pro",
        descriptor: "needs key",
        section: ModelSection::Deepseek,
    },
];

pub(crate) const VISIBLE_MODEL_CHOICES: [usize; 10] = [0, 3, 4, 5, 6, 7, 8, 9, 10, 11];

pub(crate) fn provider_model_for_display(display: &str) -> &str {
    MODEL_CHOICES
        .iter()
        .find(|choice| choice.display == display)
        .map(|choice| choice.provider_model)
        .unwrap_or(display)
}
