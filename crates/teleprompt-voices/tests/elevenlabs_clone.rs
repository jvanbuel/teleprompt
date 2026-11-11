//! Making an ElevenLabs voice from recordings: one upload of them all,
//! under the voice's name.

use teleprompt_testkit::http as stub;

use std::collections::BTreeMap;

use stub::{spawn, Reply};
use teleprompt_voice::{VoiceBackend, VoiceSample as Sample};
use teleprompt_voices::elevenlabs::{ElevenLabsConfig, ElevenLabsVoice};

const VOICES: &str = "GET /v1/voices";
const ADD: &str = "POST /v1/voices/add";

/// The key comes from a variable cargo sets for every test run.
fn backend(base_url: &str) -> ElevenLabsVoice {
    ElevenLabsVoice::new(ElevenLabsConfig {
        base_url: base_url.to_string(),
        api_key_env: "CARGO_PKG_NAME".to_string(),
        ..ElevenLabsConfig::default()
    })
    .unwrap()
}

fn sample(file: &str) -> Sample {
    Sample {
        file: file.to_string(),
        wav: b"RIFF....WAVEfmt ".to_vec(),
        text: "Welkom bij Acme.".to_string(),
    }
}

fn listed(names: &[&str]) -> Reply {
    let voices: Vec<_> = names
        .iter()
        .map(|n| serde_json::json!({ "voice_id": format!("id-{n}"), "name": n }))
        .collect();
    Reply::json(serde_json::json!({ "voices": voices }))
}

#[tokio::test]
async fn a_voice_is_its_recordings_uploaded_under_its_name() {
    let s = spawn(BTreeMap::from([
        (VOICES, listed(&["George"])),
        (
            ADD,
            Reply::json(serde_json::json!({ "voice_id": "v-9", "requires_verification": false })),
        ),
    ]))
    .await;
    let made = backend(&s.base_url)
        .clone_voice("Jan", "nl", &[sample("welcome.wav"), sample("deploy.wav")])
        .await
        .unwrap();
    assert_eq!((made.name.as_str(), made.id.as_str()), ("Jan", "v-9"));

    let added = s.requests_to(ADD);
    assert_eq!(added.len(), 1, "one upload");
    assert!(added[0]
        .head
        .to_ascii_lowercase()
        .contains("xi-api-key: teleprompt-voices"));
    let form = added[0].text();
    assert!(
        form.contains("name=\"name\"") && form.contains("Jan"),
        "{form}"
    );
    for file in ["welcome.wav", "deploy.wav"] {
        assert!(
            form.contains(&format!("name=\"files\"; filename=\"{file}\"")),
            "{form}"
        );
    }
}

#[tokio::test]
async fn a_name_already_taken_is_refused_before_anything_is_uploaded() {
    let s = spawn(BTreeMap::from([(VOICES, listed(&["Jan"]))])).await;
    let err = backend(&s.base_url)
        .clone_voice("jan", "nl", &[sample("a.wav")])
        .await
        .unwrap_err()
        .to_string();
    assert!(err.contains("Jan") && err.contains("already"), "{err}");
    assert!(s.requests_to(ADD).is_empty());
}
