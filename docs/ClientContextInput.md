# ClientContextInput

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**r#type** | **String** | 宿主上下文类型（如 form、page 等）。 / Host context type (such as form or page). |
**revision** | Option<**String**> | 字段 revision / revision field。 | [optional]
**summary** | Option<**String**> | 字段 summary / summary field。 | [optional]
**state** | **std::collections::HashMap<String, serde_json::Value>** | 宿主当前结构化状态快照（如表单值与校验错误）。 / Structured host state snapshot (such as form values and validation errors). |

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


