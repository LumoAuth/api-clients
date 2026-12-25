

# AdminAgentStopsListResponseDataItem


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**id** | **Integer** |  |  [optional] |
|**agentId** | **String** |  |  [optional] |
|**agentName** | **String** |  |  [optional] |
|**stoppedAt** | **OffsetDateTime** |  |  [optional] |
|**statusAfter** | [**StatusAfterEnum**](#StatusAfterEnum) |  |  [optional] |
|**cause** | [**CauseEnum**](#CauseEnum) |  |  [optional] |
|**rule** | **String** |  |  [optional] |
|**resumedAt** | **OffsetDateTime** |  |  [optional] |
|**latestTokenExpiry** | **OffsetDateTime** |  |  [optional] |



## Enum: StatusAfterEnum

| Name | Value |
|---- | -----|
| SUSPENDED | &quot;suspended&quot; |
| REVOKED | &quot;revoked&quot; |
| INACTIVE | &quot;inactive&quot; |
| DELETED | &quot;deleted&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



## Enum: CauseEnum

| Name | Value |
|---- | -----|
| MANUAL | &quot;manual&quot; |
| RULE | &quot;rule&quot; |
| SYSTEM | &quot;system&quot; |
| TEST | &quot;test&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



