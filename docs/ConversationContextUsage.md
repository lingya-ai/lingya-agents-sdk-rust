# ConversationContextUsage

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**system_prompt_tokens** | **i32** | 字段 systemPromptTokens / system prompt tokens field。 |
**session_message_tokens** | **i32** | 字段 sessionMessageTokens / session message tokens field。 |
**max_context_tokens** | **i32** | 字段 maxContextTokens / max context tokens field。 |
**tool_definition_tokens** | **i32** | 字段 toolDefinitionTokens / tool definition tokens field。 |
**protocol_reserve_tokens** | **i32** | 字段 protocolReserveTokens / protocol reserve tokens field。 |
**active_context_tokens** | **i64** | 字段 activeContextTokens / active context tokens field。 |
**requested_output_tokens** | **i32** | 字段 requestedOutputTokens / requested output tokens field。 |
**message_assembly_reserve_tokens** | **i32** | 字段 messageAssemblyReserveTokens / message assembly reserve tokens field。 |
**required_context_tokens** | **i64** | 字段 requiredContextTokens / required context tokens field。 |
**active_usage_ratio** | Option<**f64**> | 字段 activeUsageRatio / active usage ratio field。 | [optional]
**required_usage_ratio** | Option<**f64**> | 字段 requiredUsageRatio / required usage ratio field。 | [optional]
**calculation_source** | **String** | 字段 calculationSource / calculation source field。 |
**provider_confirmed_input_tokens** | Option<**i64**> | 供应商最近一次真实计费回报确认的纯输入 Token 数；无有效锚点时为 null。 / Provider-confirmed input token count from the latest billing anchor; null when unavailable. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


