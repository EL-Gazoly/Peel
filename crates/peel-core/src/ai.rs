//! Claude's opinion, asked through Anthropic's SDK with a fixed answer shape.

use std::time::Duration;

use anthropic::{
    types::beta::messages::{
        BetaContentBlock, BetaEffortLevel, BetaFallbacksParam, BetaJsonOutputFormat,
        BetaMessageParam, BetaOutputConfig, BetaStopReason, MessageCreateParams,
    },
    CallError, Client,
};
use serde::{de::DeserializeOwned, Deserialize};
use serde_json::{json, Value};

use crate::{runes::RunePage, stats::BuildPage};

/// Champion select gives no more than this.
pub const TIMEOUT: Duration = Duration::from_secs(8);

#[derive(Debug, Clone, PartialEq)]
pub struct PickRequest {
    /// Grouped champions still available. The answer must be one of these.
    pub champions: Vec<String>,
    pub context: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct PickAdvice {
    pub champion: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RuneRequest {
    pub context: String,
    /// One of these is chosen whole, by its number from 1.
    pub pages: Vec<BuildPage>,
    /// Two of these.
    pub spells: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RuneAdvice {
    pub page: RunePage,
    pub spells: [u32; 2],
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BuildRequest {
    pub context: String,
    /// Only these items may be chosen.
    pub items: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BuildAdvice {
    /// The order to buy in, each with why it differs from the usual (or "").
    pub items: Vec<(u32, String)>,
}

const PLAN_LINES: usize = 5;

/// How to choose items, for both questions about them.
pub(crate) const BUILD_ADVICE: &str = "Build for this enemy team, not for the most games: the candidates \
and the usual order show what is popular, and every item you may use is open to you, with numbers or \
without. Look at what all five enemies are and what they buy. Against champions who stack health or \
armour, take damage by share of health or armour penetration; against assassins or burst that can kill \
me at once, take an item that keeps me alive. Take at most one armour penetration item, and at most \
one of Immortal Shieldbow and Maw of Malmortius.";

const SYSTEM: &str = "You advise a League of Legends player during champion select. \
Use the numbers given; they are newer than what you remember. Where numbers are missing, reason from \
what the champions do (range, poke, all-in, crowd control, escapes, power spikes) and say how the lane \
would likely be played. Keep the reason to two short sentences in plain English.";

pub struct Advisor {
    client: Client,
    model: String,
}

impl Advisor {
    pub fn new(
        key: &str,
        model: &str,
        base_url: Option<&str>,
        timeout: Duration,
    ) -> Result<Self, String> {
        let mut builder = Client::builder()
            .api_key(key)
            .timeout(timeout)
            .max_retries(0);
        if let Some(url) = base_url {
            builder = builder.base_url(url);
        }
        Ok(Advisor {
            client: builder.build().map_err(|e| e.to_string())?,
            model: model.to_owned(),
        })
    }

    pub async fn pick(&self, request: &PickRequest) -> Result<PickAdvice, String> {
        let schema = object(json!({
            "champion": {"type": "string", "enum": request.champions},
            "reason": {"type": "string"},
        }));
        self.ask(&request.context, schema).await
    }

    pub async fn build(&self, request: &BuildRequest) -> Result<BuildAdvice, String> {
        #[derive(Deserialize)]
        struct Step {
            id: u32,
            reason: String,
        }
        #[derive(Deserialize)]
        struct Answer {
            items: Vec<Step>,
        }
        let step = object(json!({
            "id": {"type": "integer", "enum": request.items},
            "reason": {"type": "string"},
        }));
        let schema = object(json!({"items": {"type": "array", "items": step}}));
        let answer: Answer = self.ask(&request.context, schema).await?;
        Ok(BuildAdvice {
            items: answer.items.into_iter().map(|s| (s.id, s.reason)).collect(),
        })
    }

    /// A short plan for the game about to start.
    pub async fn plan(&self, context: &str) -> Result<Vec<String>, String> {
        #[derive(Deserialize)]
        struct Answer {
            lines: Vec<String>,
        }
        let schema = object(json!({
            "lines": {"type": "array", "items": {"type": "string"}},
        }));
        let mut answer: Answer = self.ask(context, schema).await?;
        // The screens list each line once.
        let mut said = std::collections::HashSet::new();
        answer
            .lines
            .retain(|l| !l.trim().is_empty() && said.insert(l.clone()));
        answer.lines.truncate(PLAN_LINES);
        if answer.lines.is_empty() {
            return Err("Claude sent no plan".into());
        }
        Ok(answer.lines)
    }

    pub async fn runes(&self, request: &RuneRequest) -> Result<RuneAdvice, String> {
        #[derive(Deserialize)]
        struct Answer {
            page: usize,
            spells: [u32; 2],
            reason: String,
        }
        let numbers: Vec<usize> = (1..=request.pages.len()).collect();
        let schema = object(json!({
            "page": {"type": "integer", "enum": numbers},
            "spells": {"type": "array", "items": {"type": "integer", "enum": request.spells}},
            "reason": {"type": "string"},
        }));
        let a: Answer = self.ask(&request.context, schema).await?;
        let chosen = a.page.checked_sub(1).and_then(|i| request.pages.get(i));
        Ok(RuneAdvice {
            page: chosen.ok_or("Claude chose a page that is not there")?.page,
            spells: a.spells,
            reason: a.reason,
        })
    }

    async fn ask<T: DeserializeOwned>(&self, context: &str, schema: Value) -> Result<T, String> {
        let mut params =
            MessageCreateParams::new(self.model.as_str(), [BetaMessageParam::user(context)], 4096)
                .system(SYSTEM.to_owned())
                .output_config(
                    BetaOutputConfig::new()
                        .effort(BetaEffortLevel::Low)
                        .format(BetaJsonOutputFormat::new(schema)),
                );
        // Sonnet's safety checks can refuse; the server can answer with another model.
        if self.model.contains("sonnet") {
            params = params
                .add_beta("server-side-fallback-2026-07-01")
                .fallbacks(BetaFallbacksParam::Default);
        }
        let message = self
            .client
            .beta()
            .messages()
            .create(params)
            .await
            .map_err(|e| match e {
                CallError::Timeout(_) => "Claude took too long".to_owned(),
                CallError::Connection(_) => "Claude could not be reached".to_owned(),
                CallError::Api(e) if format!("{:?}", e.kind()).contains("Authentication") => {
                    "Anthropic rejected your key. Paste a new one in Settings".to_owned()
                }
                CallError::Api(e) => format!("Claude refused the request: {:?}", e.kind()),
                _ => "Claude's reply could not be read".to_owned(),
            })?;
        if message.stop_reason != Some(BetaStopReason::EndTurn) {
            return Err("Claude did not finish its answer".into());
        }
        let text = message
            .content
            .iter()
            .rev()
            .find_map(|block| match block {
                BetaContentBlock::Text(text) => Some(text.text.as_str()),
                _ => None,
            })
            .ok_or("Claude sent no answer")?;
        serde_json::from_str(text)
            .map_err(|_| "Claude's answer was not in the expected form".into())
    }
}

/// An object schema in which every property is required.
fn object(properties: Value) -> Value {
    let required: Vec<&String> = properties
        .as_object()
        .into_iter()
        .flat_map(|m| m.keys())
        .collect();
    json!({"type": "object", "additionalProperties": false,
           "required": required, "properties": properties})
}
