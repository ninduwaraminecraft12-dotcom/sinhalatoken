//! SinhalaToken Core — pure-Rust (`std` only) analyzer measuring the
//! Sinhala & Singlish LLM "token tax" relative to English.

pub mod json;
pub mod mcp;

use std::fmt::Write;

use json::JsonValue;

#[derive(Debug, Clone, Default)]
pub struct ScriptStats {
    pub bytes: usize,
    pub chars: usize,
    pub words: usize,
    pub sinhala_chars: usize,
    pub sinhala_vowel_signs: usize, // dependent vowel signs (pilla)
    pub sinhala_hal_kirima: usize,  // U+0DCA
    pub zwj_count: usize,           // U+200D (hidden conjunct cost!)
    pub tamil_chars: usize,
    pub ascii_chars: usize,
    pub other_unicode: usize,
    pub est_tokens_claude: u64,
    pub est_tokens_gpt4o: u64,
    pub est_tokens_multilingual: u64,
    pub claude_sonnet_per_1k_usd: f64,
    pub gpt4o_per_1k_usd: f64,
    pub gemini_flash_per_1k_usd: f64,
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn round4(v: f64) -> f64 {
    (v * 10_000.0).round() / 10_000.0
}

pub fn analyze_text(text: &str) -> ScriptStats {
    let mut s = ScriptStats {
        bytes: text.len(),
        chars: text.chars().count(),
        words: text.split_whitespace().count(),
        ..Default::default()
    };

    let mut c_score = 0.0f64;
    let mut g_score = 0.0f64;
    let mut m_score = 0.0f64;

    for ch in text.chars() {
        let cp = ch as u32;
        if ch == '\u{200D}' {
            s.zwj_count += 1;
            // ZWJ splits words into extra byte/fallback tokens in most tokenizers
            c_score += 1.5;
            g_score += 1.25;
            m_score += 0.85;
        } else if (0x0D80..=0x0DFF).contains(&cp) {
            s.sinhala_chars += 1;
            if cp == 0x0DCA {
                s.sinhala_hal_kirima += 1;
                c_score += 1.65;
                g_score += 1.45;
                m_score += 0.90;
            } else if (0x0DCF..=0x0DDF).contains(&cp) || cp == 0x0DF2 || cp == 0x0DF3 {
                s.sinhala_vowel_signs += 1;
                c_score += 1.55;
                g_score += 1.35;
                m_score += 0.85;
            } else {
                c_score += 2.05;
                g_score += 1.65;
                m_score += 1.05;
            }
        } else if (0x0B80..=0x0BFF).contains(&cp) {
            s.tamil_chars += 1;
            c_score += 1.90;
            g_score += 1.50;
            m_score += 0.95;
        } else if ch.is_ascii() {
            s.ascii_chars += 1;
            if ch.is_ascii_alphanumeric() {
                c_score += 0.25;
                g_score += 0.24;
                m_score += 0.26;
            } else if ch.is_ascii_whitespace() {
                c_score += 0.16;
                g_score += 0.15;
                m_score += 0.16;
            } else {
                c_score += 0.55;
                g_score += 0.50;
                m_score += 0.55;
            }
        } else {
            s.other_unicode += 1;
            c_score += 1.40;
            g_score += 1.20;
            m_score += 0.90;
        }
    }

    if s.chars > 0 {
        s.est_tokens_claude = (c_score.ceil() as u64).max(1);
        s.est_tokens_gpt4o = (g_score.ceil() as u64).max(1);
        s.est_tokens_multilingual = (m_score.ceil() as u64).max(1);
    }

    // Input cost per 1,000 identical prompts (USD)
    s.claude_sonnet_per_1k_usd = round4((s.est_tokens_claude as f64 / 1_000.0) * 3.0);
    s.gpt4o_per_1k_usd = round4((s.est_tokens_gpt4o as f64 / 1_000.0) * 2.5);
    s.gemini_flash_per_1k_usd = round4((s.est_tokens_multilingual as f64 / 1_000.0) * 0.3);
    s
}

impl ScriptStats {
    pub fn bytes_per_char(&self) -> f64 {
        if self.chars == 0 {
            0.0
        } else {
            round2(self.bytes as f64 / self.chars as f64)
        }
    }

    pub fn to_json(&self) -> JsonValue {
        JsonValue::obj()
            .with_field("bytes", JsonValue::Num(self.bytes as f64))
            .with_field("chars", JsonValue::Num(self.chars as f64))
            .with_field("words", JsonValue::Num(self.words as f64))
            .with_field("bytes_per_char", JsonValue::Num(self.bytes_per_char()))
            .with_field("sinhala_chars", JsonValue::Num(self.sinhala_chars as f64))
            .with_field(
                "sinhala_vowel_signs",
                JsonValue::Num(self.sinhala_vowel_signs as f64),
            )
            .with_field(
                "sinhala_hal_kirima",
                JsonValue::Num(self.sinhala_hal_kirima as f64),
            )
            .with_field("zwj_count", JsonValue::Num(self.zwj_count as f64))
            .with_field("tamil_chars", JsonValue::Num(self.tamil_chars as f64))
            .with_field("ascii_chars", JsonValue::Num(self.ascii_chars as f64))
            .with_field("other_unicode", JsonValue::Num(self.other_unicode as f64))
            .with_field("est_tokens_claude", JsonValue::Num(self.est_tokens_claude as f64))
            .with_field("est_tokens_gpt4o", JsonValue::Num(self.est_tokens_gpt4o as f64))
            .with_field(
                "est_tokens_multilingual",
                JsonValue::Num(self.est_tokens_multilingual as f64),
            )
            .with_field(
                "claude_sonnet_per_1k_usd",
                JsonValue::Num(self.claude_sonnet_per_1k_usd),
            )
            .with_field("gpt4o_per_1k_usd", JsonValue::Num(self.gpt4o_per_1k_usd))
            .with_field(
                "gemini_flash_per_1k_usd",
                JsonValue::Num(self.gemini_flash_per_1k_usd),
            )
    }
}

pub fn compare_pair(sinhala: &str, english: &str, singlish: Option<&str>) -> JsonValue {
    let si = analyze_text(sinhala);
    let en = analyze_text(english);
    let tax_claude = if en.est_tokens_claude > 0 {
        round2(si.est_tokens_claude as f64 / en.est_tokens_claude as f64)
    } else {
        0.0
    };
    let tax_gpt4o = if en.est_tokens_gpt4o > 0 {
        round2(si.est_tokens_gpt4o as f64 / en.est_tokens_gpt4o as f64)
    } else {
        0.0
    };
    let tax_multilingual = if en.est_tokens_multilingual > 0 {
        round2(si.est_tokens_multilingual as f64 / en.est_tokens_multilingual as f64)
    } else {
        0.0
    };

    let mut obj = JsonValue::obj()
        .with_field("sinhala", si.to_json())
        .with_field("english", en.to_json())
        .with_field("tax_multiplier_claude", JsonValue::Num(tax_claude))
        .with_field("tax_multiplier_gpt4o", JsonValue::Num(tax_gpt4o))
        .with_field(
            "tax_multiplier_multilingual",
            JsonValue::Num(tax_multilingual),
        );

    if let Some(sg_text) = singlish {
        let sg = analyze_text(sg_text);
        let sg_tax = if en.est_tokens_claude > 0 {
            round2(sg.est_tokens_claude as f64 / en.est_tokens_claude as f64)
        } else {
            0.0
        };
        obj = obj
            .with_field("singlish", sg.to_json())
            .with_field("singlish_tax_multiplier_claude", JsonValue::Num(sg_tax));
    }
    obj
}

pub struct BenchSample {
    pub label: &'static str,
    pub english: &'static str,
    pub singlish: &'static str,
    pub sinhala: &'static str,
}

pub const BENCH_CORPUS: &[BenchSample] = &[
    BenchSample {
        label: "Greeting",
        english: "Hello, how are you doing today?",
        singlish: "Ayubowan, oyaata adha kohomadha?",
        sinhala: "ආයුබෝවන්, ඔයාට අද කොහොමද?",
    },
    BenchSample {
        label: "Bug Report",
        english: "The login API returns a 500 error when the password is empty.",
        singlish: "Password eka empty unama login API eken 500 error ekak enawa.",
        sinhala: "මුරපදය හිස් වූ විට පිවිසුම් API එකෙන් 500 දෝෂයක් ලැබේ.",
    },
    BenchSample {
        label: "Code Review",
        english: "Please optimize this database query and add proper error handling.",
        singlish: "Me database query eka optimize karala hari error handling danna.",
        sinhala: "කරුණාකර මෙම දත්ත ගබඩා විමසුම ප්‍රශස්ත කර නිවැරදි දෝෂ හැසිරවීම එක් කරන්න.",
    },
];

pub fn benchmark_markdown() -> String {
    let mut out = String::new();
    let _ = writeln!(out, "# SinhalaToken Benchmark — Token Tax Report");
    let _ = writeln!(out);
    let _ = writeln!(out, "| Sample | English Tokens | Singlish Tokens | Sinhala Tokens | ZWJ Count | Tax (Claude est.) | Tax (GPT-4o est.) |");
    let _ = writeln!(out, "| :--- | ---: | ---: | ---: | ---: | ---: | ---: |");
    for sample in BENCH_CORPUS {
        let en = analyze_text(sample.english);
        let sg = analyze_text(sample.singlish);
        let si = analyze_text(sample.sinhala);
        let tc = round2(si.est_tokens_claude as f64 / en.est_tokens_claude.max(1) as f64);
        let tg = round2(si.est_tokens_gpt4o as f64 / en.est_tokens_gpt4o.max(1) as f64);
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {} | {:.2}x | {:.2}x |",
            sample.label,
            en.est_tokens_claude,
            sg.est_tokens_claude,
            si.est_tokens_claude,
            si.zwj_count,
            tc,
            tg
        );
    }
    out
}

pub fn benchmark_json() -> JsonValue {
    let rows = BENCH_CORPUS
        .iter()
        .map(|s| {
            compare_pair(s.sinhala, s.english, Some(s.singlish))
                .with_field("label", JsonValue::Str(s.label.to_string()))
        })
        .collect();
    JsonValue::Arr(rows)
}
