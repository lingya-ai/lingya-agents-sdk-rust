# EventUsage

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**input_tokens** | **i64** | 输入 Token 数 / input token count。 |
**output_tokens** | **i64** | 输出 Token 数 / output token count。 |
**total_tokens** | **i64** | 总 Token 数 / total token count。 | [readonly]
**prompt_tokens** | Option<**i64**> | 输入 Token 数的兼容别名（过渡期双写）。 / Compatibility alias of inputTokens emitted during transition. | [optional]
**completion_tokens** | Option<**i64**> | 输出 Token 数的兼容别名（过渡期双写）。 / Compatibility alias of outputTokens emitted during transition. | [optional]
**input_token_breakdown** | Option<[**models::InputTokenBreakdown**](InputTokenBreakdown.md)> | 字段 inputTokenBreakdown / input token breakdown field。 | [optional]
**reasoning_tokens** | Option<**i64**> | 字段 reasoningTokens / reasoning tokens field。 | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


