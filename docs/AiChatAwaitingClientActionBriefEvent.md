# AiChatAwaitingClientActionBriefEvent

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**r#type** | **Type** | 类型判别值 / type discriminator。 (enum: tool-execution-awaiting-client-action) |
**call_id** | **String** | 字段 callId / call id field。 |
**tool_call_id** | **String** | 字段 toolCallId / tool call id field。 |
**tool_name** | **String** | 字段 toolName / tool name field。 |
**arguments** | **std::collections::HashMap<String, serde_json::Value>** | 模型传入客户端工具的结构化参数对象。 / Structured JSON arguments passed by the model to the client tool. |
**server_now** | Option<**chrono::DateTime<chrono::FixedOffset>**> | 字段 serverNow / server now field。 | [optional]
**timeout_seconds** | **i32** | 字段 timeoutSeconds / timeout seconds field。 |

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


