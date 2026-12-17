# ClientToolResultInput

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**call_id** | **String** | 由 tool-execution-awaiting-client-action 下发的调用标识。 / Call identifier issued by tool-execution-awaiting-client-action. |
**conversation_id** | **String** | 会话 ID，用于归属校验。 / Conversation ID for ownership verification. |
**message_id** | **String** | 消息 ID，用于归属校验。 / Message ID for ownership verification. |
**status** | **Status** | 客户端执行结果状态。 / Client-side execution result status. (enum: SUCCESS, ERROR, REJECTED) |
**output** | Option<**std::collections::HashMap<String, serde_json::Value>**> | 客户端返回的结构化结果对象（序列化后不超过 32 KiB）。 / Structured result object returned by the client (at most 32 KiB serialized). | [optional]
**error_message** | Option<**String**> | 字段 errorMessage / error message field。 | [optional]
**updated_context** | Option<[**models::ClientContextInput**](ClientContextInput.md)> | 字段 updatedContext / updated context field。 | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


