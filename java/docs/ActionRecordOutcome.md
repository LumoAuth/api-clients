

# ActionRecordOutcome

For a record with the result pending: the answer that was recorded later. The record itself never changes. null while no answer is recorded, and for every other record.

## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**result** | [**ResultEnum**](#ResultEnum) |  |  [optional] |
|**recordId** | **String** |  |  [optional] |
|**recordedAt** | **OffsetDateTime** |  |  [optional] |



## Enum: ResultEnum

| Name | Value |
|---- | -----|
| APPROVED | &quot;approved&quot; |
| DENIED | &quot;denied&quot; |
| EXPIRED | &quot;expired&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



