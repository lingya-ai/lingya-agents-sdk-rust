# ConversationSchedule

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**schedule_uk** | **String** | 字段 scheduleUk / schedule uk field。 |
**kind** | **Kind** | 字段 kind / kind field。 (enum: ONCE, CRON) |
**status** | **Status** | 当前状态 / current status。 (enum: ENABLED, PAUSED, CANCELLED, COMPLETED, MISSED) |
**title** | **String** | 标题 / title。 |
**prompt** | **String** | 字段 prompt / prompt field。 |
**fire_at** | Option<**String**> | 字段 fireAt / fire at field。 |
**cron** | Option<**String**> | 字段 cron / cron field。 |
**zone** | **String** | 字段 zone / zone field。 |
**next_fire_time** | Option<**chrono::DateTime<chrono::FixedOffset>**> | 字段 nextFireTime / next fire time field。 |
**last_fire_time** | Option<**chrono::DateTime<chrono::FixedOffset>**> | 字段 lastFireTime / last fire time field。 |
**paused_time** | Option<**chrono::DateTime<chrono::FixedOffset>**> | 字段 pausedTime / paused time field。 |
**cancelled_time** | Option<**chrono::DateTime<chrono::FixedOffset>**> | 字段 cancelledTime / cancelled time field。 |
**revision** | **i64** | 字段 revision / revision field。 |
**created_time** | **chrono::DateTime<chrono::FixedOffset>** | 创建时间 / creation time。 |
**last_update_time** | **chrono::DateTime<chrono::FixedOffset>** | 最后更新时间 / last update time。 |
**last_fire** | Option<[**models::ConversationScheduleFire**](ConversationScheduleFire.md)> | 字段 lastFire / last fire field。 |
**missed_time** | Option<**chrono::DateTime<chrono::FixedOffset>**> | 字段 missedTime / missed time field。 |

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


