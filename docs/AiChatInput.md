# AiChatInput

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**query** | Option<**String**> | 用户消息内容；只上传附件时可为空串，query 与 files 至少一个非空。 / Message text; may be empty when sending attachments only. At least one of query or files must be non-empty. | [optional]
**conversation_id** | Option<**String**> | 会话 ID / conversation ID。 | [optional]
**chat_model_spec** | Option<[**models::ChatModelSpec**](ChatModelSpec.md)> | 字段 chatModelSpec / chat model spec field。 | [optional]
**files** | Option<[**Vec<models::AiChatFileRef>**](AiChatFileRef.md)> | 字段 files / files field。 | [optional]
**plan_mode** | Option<**bool**> | 计划模式；省略时沿用会话设置。 / Plan mode; omitted values preserve the conversation setting. | [optional]
**goal_mode** | Option<**bool**> | 创建新目标；不能与计划模式同时开启，目标正文最多 4000 字符。 / Create a goal; cannot be enabled together with plan mode, and the objective is limited to 4000 characters. | [optional]
**reference_conversations** | Option<[**Vec<models::ConversationReferenceInput>**](ConversationReferenceInput.md)> | 本条消息显式引用的历史会话；只表达意图，不授予读取权限。 / Historical conversations explicitly referenced by this message; intent only and grants no read access. | [optional]
**conversation_group_id** | Option<**i64**> | 字段 conversationGroupId / conversation group id field。 | [optional]
**client_message_id** | Option<**String**> | 字段 clientMessageId / client message id field。 | [optional]
**image_edit_intents** | Option<[**Vec<models::ImageEditIntentInput>**](ImageEditIntentInput.md)> | 结构化图片编辑意图列表（最多 16 条）。 / Structured image-edit intents (at most 16 items). | [optional]
**client_tools** | Option<[**Vec<models::ClientToolDefinitionInput>**](ClientToolDefinitionInput.md)> | 本回合可用的客户端工具定义；仅当前请求生效，不跨回合持久保存，且在计划模式/目标模式/插队模式下受限。 / Client-side tool definitions available for this turn only; not persisted across turns and restricted in plan, goal, and steer modes. | [optional]
**client_context** | Option<[**models::ClientContextInput**](ClientContextInput.md)> | 宿主当前状态快照（如表单值与修订号），每回合动态注入模型消息而不写入系统提示词。 / Current host state snapshot (such as form values and revision) injected dynamically per turn without mutating the system prompt. | [optional]
**placement** | Option<[**models::AgentMessagePlacementIntent**](AgentMessagePlacementIntent.md)> | 提交消息时请求的投递位置意图（QUEUE 或 STEER）；缺省按 QUEUE 排队，服务端可能按活动回合与模式限制降级为排队。 / Requested message placement intent (QUEUE or STEER); defaults to QUEUE and may fall back to queueing depending on turn state and mode restrictions. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


