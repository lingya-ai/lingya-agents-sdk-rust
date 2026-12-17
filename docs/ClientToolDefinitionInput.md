# ClientToolDefinitionInput

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **String** | 外部工具名称（不含 client__ 前缀，字母开头，长度 1-56）。 / External client tool name without the client__ prefix (starts with a letter, 1-56 chars). |
**description** | **String** | 供模型理解的工具功能描述。 / Human-readable description for the model. |
**input_schema** | **std::collections::HashMap<String, serde_json::Value>** | 工具输入参数的 JSON Schema 对象。 / JSON Schema object describing the tool input parameters. |
**read_only** | Option<**bool**> | 是否为只读工具；计划模式下仅允许只读客户端工具。 / Whether the tool is read-only; plan mode permits only read-only client tools. | [optional][default to false]
**timeout_seconds** | Option<**i32**> | 等待外部客户端回传结果的超时秒数（5-300，默认 60）。 / Timeout in seconds waiting for the client tool result (5-300, default 60). | [optional][default to 60]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


