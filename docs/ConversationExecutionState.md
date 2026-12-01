# ConversationExecutionState

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**state** | **State** | 字段 state / state field。 (enum: IDLE, ACQUIRED, RUNNING, INTERRUPTING, COMPLETING, RECOVERING, SUCCEEDED, FAILED, CANCELLED, EXPIRED) |
**epoch** | **i64** | 字段 epoch / epoch field。 |
**message_id** | Option<**String**> | 消息 ID / message ID。 |
**user_action_required** | **bool** | 字段 userActionRequired / user action required field。 |
**user_action_tool_name** | Option<**String**> | 字段 userActionToolName / user action tool name field。 |
**terminal_reason** | Option<**String**> | 字段 terminalReason / terminal reason field。 |
**heartbeat_time** | Option<**chrono::DateTime<chrono::FixedOffset>**> | 字段 heartbeatTime / heartbeat time field。 |

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


