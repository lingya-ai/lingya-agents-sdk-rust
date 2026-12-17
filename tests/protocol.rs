use std::fs;
use std::path::PathBuf;

use lingya_agents_sdk::client::sign_canonical;
use serde::Deserialize;

#[derive(Deserialize)]
struct Vectors {
    cases: Vec<Vector>,
}

#[derive(Deserialize)]
struct Vector {
    secret: String,
    canonical: String,
    signature: String,
}

#[test]
fn matches_every_published_hmac_vector() {
    let path = contract_root().join("test-vectors/hmac-v1.json");
    let vectors: Vectors = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    for vector in vectors.cases {
        assert_eq!(
            sign_canonical(&vector.secret, &vector.canonical).unwrap(),
            vector.signature
        );
    }
}

#[test]
fn production_api_and_models_do_not_use_dynamic_json_or_maps() {
    let source_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    for path in rust_sources(&source_root) {
        let source = fs::read_to_string(&path).unwrap();
        let source = if path.file_name().unwrap() == "conversation_user_message.rs" {
            source.replace(
                "std::collections::HashMap<String, serde_json::Value>",
                "BackendMetadata",
            )
        } else if path.file_name().unwrap() == "generate_pre_signed_url_output.rs" {
            // Object-storage form fields are a string-to-string map by protocol design.
            source.replace("std::collections::HashMap<String, String>", "FormFields")
        } else if path.file_name().unwrap() == "generate_pre_signed_url_input.rs" {
            // Presign metadata is a caller-defined JSON map by protocol design.
            source.replace(
                "std::collections::HashMap<String, serde_json::Value>",
                "PresignMetadata",
            )
        } else if matches!(
            path.file_name().and_then(|v| v.to_str()),
            Some(
                "client_tool_definition_input.rs"
                    | "client_context_input.rs"
                    | "ai_chat_awaiting_client_action_brief_event.rs"
                    | "client_tool_call_status_output.rs"
                    | "client_tool_result_input.rs"
            )
        ) {
            // Client-side tools carry caller-defined JSON Schema, arguments, state, and output maps.
            source.replace(
                "std::collections::HashMap<String, serde_json::Value>",
                "ClientToolPayloadMap",
            )
        } else {
            source
        };
        assert!(
            !source.contains("serde_json::Value"),
            "{} uses dynamic JSON",
            path.display()
        );
        assert!(
            !source.contains("HashMap<"),
            "{} uses a map model",
            path.display()
        );
    }
}

fn rust_sources(directory: &std::path::Path) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for entry in fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            paths.extend(rust_sources(&path));
        } else if path.extension().and_then(|value| value.to_str()) == Some("rs") {
            paths.push(path);
        }
    }
    paths
}

fn contract_root() -> PathBuf {
    std::env::var_os("LINGYA_CONTRACT_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")))
}

#[test]
fn ungrouping_preserves_explicit_null() {
    let input = lingya_agents_sdk::models::UpdateConversationGroupInput::new(None);
    assert_eq!(
        serde_json::to_value(input).unwrap(),
        serde_json::json!({"groupId": null})
    );
}

#[test]
fn decodes_new_and_updated_sse_events_and_tool_extensions() {
    use lingya_agents_sdk::{
        decode_ai_chat_brief_event, decode_tool_extension, AiChatBriefEvent, KnowledgeCitation,
        ToolExtension,
    };

    let steer = decode_ai_chat_brief_event(
        r#"{"type":"user-steer","steerMessageId":"msg-2","query":"adjust","imageEditIntents":[{"sourcePath":"attachments/a.png","editMode":"REFERENCE_EDIT"}]}"#,
    )
    .unwrap();
    assert_eq!(steer.event_type(), "user-steer");
    assert!(matches!(steer, AiChatBriefEvent::UserSteer(_)));

    let awaiting_client = decode_ai_chat_brief_event(
        r#"{"type":"tool-execution-awaiting-client-action","callId":"call-1","toolCallId":"tc-1","toolName":"form_patch_fields","arguments":{"amount":500},"serverNow":"2026-01-15T08:00:00Z","timeoutSeconds":60}"#,
    )
    .unwrap();
    assert!(matches!(
        awaiting_client,
        AiChatBriefEvent::ToolExecutionAwaitingClientAction(_)
    ));

    let awaiting_input = decode_ai_chat_brief_event(
        r#"{"type":"tool-execution-awaiting-user-input","toolCallId":"tc-2","toolName":"ask_user","questionId":"q-1","question":"Continue?","options":[{"text":"Yes","recommended":true}],"multiple":false,"serverNow":null,"timeoutSeconds":30}"#,
    )
    .unwrap();
    assert!(matches!(
        awaiting_input,
        AiChatBriefEvent::ToolExecutionAwaitingUserInput(_)
    ));

    for internal in ["chat-client-request", "chat-client-response"] {
        let raw = format!(r#"{{"type":"{internal}"}}"#);
        let decoded = decode_ai_chat_brief_event(&raw).unwrap();
        assert!(matches!(decoded, AiChatBriefEvent::Unknown(_)));
    }

    let plan = decode_tool_extension(
        r#"{"category":"planApproval","content":{"previewFileId":1,"serverNow":"2026-01-01T00:00:00Z","approvalTimeoutAt":"2026-01-01T00:30:00Z","approved":false,"feedback":"revise"},"specialRender":true}"#,
    )
    .unwrap();
    assert!(matches!(plan, ToolExtension::PlanApproval(_)));

    let image = decode_tool_extension(
        r#"{"category":"imageGeneration","content":{"fileId":10,"fileIds":[10,11],"items":[{"fileId":10,"path":"images/a.png","fileName":"a.png","mimeType":"image/png","width":512,"height":512}],"capabilities":{"enabled":true,"canReferenceEdit":true,"maxReferenceImages":4,"regionEditStrategy":"PIXEL_MASK","supportsLockRegion":true}},"specialRender":true}"#,
    )
    .unwrap();
    assert!(matches!(image, ToolExtension::ImageGeneration(_)));

    let schedule = decode_tool_extension(
        r#"{"category":"conversationSchedule","content":{"operation":"CREATE_ONCE","schedule":{"scheduleUk":"sch-1","kind":"ONCE","status":"ENABLED","title":"Remind","fireAt":"2026-01-02T09:00:00","cron":null,"zone":"Asia/Shanghai","nextFireTime":"2026-01-02T01:00:00Z","lastFireTime":null,"revision":1},"schedules":[],"hasNext":false},"specialRender":false}"#,
    )
    .unwrap();
    assert!(matches!(schedule, ToolExtension::ConversationSchedule(_)));

    let citation = decode_tool_extension(
        r#"{"category":"knowledgeCitation","content":[{"type":"CHUNK","chunkId":1,"fromSubchunk":false,"matchedSubchunks":[],"score":0.9,"source":"VECTOR","referenceId":1},{"type":"ENTITY","entityId":2,"name":"Acme","entityType":"ORG","description":null,"referenceId":2},{"type":"FUTURE_TYPE","id":3}],"specialRender":false}"#,
    )
    .unwrap();
    match citation {
        ToolExtension::KnowledgeCitation(ext) => {
            assert_eq!(ext.content.len(), 3);
            assert!(matches!(ext.content[0], KnowledgeCitation::Chunk(_)));
            assert!(matches!(ext.content[1], KnowledgeCitation::Entity(_)));
            assert!(matches!(ext.content[2], KnowledgeCitation::Unknown(_)));
        }
        other => panic!("expected KnowledgeCitation, got {other:?}"),
    }

    let client_tool = decode_tool_extension(
        r#"{"category":"clientToolExecution","content":{"callId":"call-1","toolName":"form_patch_fields","outcome":"SUCCESS","summary":"ok"},"specialRender":false}"#,
    )
    .unwrap();
    assert!(matches!(client_tool, ToolExtension::ClientToolExecution(_)));
}

#[test]
fn deserializes_http_event_list_and_batch_models_with_known_and_unknown_variants() {
    use lingya_agents_sdk::models::{
        AiChatBriefEvent, AiChatBriefEventList, AiChatEventsBatch, KnowledgeCitation, ToolExtension,
    };

    let list_json = r#"{
        "records": [
            {"type":"user-query","query":"hi"},
            {"type":"user-steer","steerMessageId":"m2","query":"adjust"},
            {"type":"tool-execution","toolId":"t1","toolName":"knowledge_search","status":"Success","action":"SEARCH","extension":{"category":"knowledgeCitation","content":[{"type":"CHUNK","chunkId":1,"fromSubchunk":false,"matchedSubchunks":[],"score":0.9,"source":"VECTOR","referenceId":1},{"type":"FUTURE_TYPE","id":9}],"specialRender":false}},
            {"type":"tool-execution","toolId":"t2","toolName":"future","status":"Success","action":"DEFAULT","extension":{"category":"futureTool","content":{"x":1},"specialRender":false}},
            {"type":"future-event","payload":42}
        ]
    }"#;
    let list: AiChatBriefEventList = serde_json::from_str(list_json).unwrap();
    assert_eq!(list.records.len(), 5);
    assert!(matches!(list.records[0], AiChatBriefEvent::UserQuery(_)));
    assert!(matches!(list.records[1], AiChatBriefEvent::UserSteer(_)));
    match &list.records[2] {
        AiChatBriefEvent::ToolExecution(event) => {
            match event.extension.as_ref().and_then(|v| v.as_deref()) {
                Some(ToolExtension::KnowledgeCitation(ext)) => {
                    assert_eq!(ext.content.len(), 2);
                    assert!(matches!(ext.content[0], KnowledgeCitation::Chunk(_)));
                    assert!(matches!(
                        ext.content[1],
                        KnowledgeCitation::UnknownKnowledgeCitation(_)
                    ));
                }
                other => panic!("expected KnowledgeCitation extension, got {other:?}"),
            }
        }
        other => panic!("expected ToolExecution, got {other:?}"),
    }
    match &list.records[3] {
        AiChatBriefEvent::ToolExecution(event) => assert!(matches!(
            event.extension.as_ref().and_then(|v| v.as_deref()),
            Some(ToolExtension::UnknownToolExtension(_))
        )),
        other => panic!("expected ToolExecution, got {other:?}"),
    }
    assert!(matches!(
        list.records[4],
        AiChatBriefEvent::UnknownAiChatBriefEvent(_)
    ));

    let batch_json = r#"{
        "records": [
            {
                "messageId": "m1",
                "events": [
                    {"type":"tool-execution-awaiting-client-action","callId":"c1","toolCallId":"tc1","toolName":"patch_form","arguments":{"amount":500},"timeoutSeconds":60},
                    {"type":"future-event","payload":7}
                ]
            }
        ],
        "skipped": []
    }"#;
    let batch: AiChatEventsBatch = serde_json::from_str(batch_json).unwrap();
    assert_eq!(batch.records.len(), 1);
    assert!(matches!(
        batch.records[0].events[0],
        AiChatBriefEvent::ToolExecutionAwaitingClientAction(_)
    ));
    assert!(matches!(
        batch.records[0].events[1],
        AiChatBriefEvent::UnknownAiChatBriefEvent(_)
    ));
}
