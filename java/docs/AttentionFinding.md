

# AttentionFinding


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**id** | **Long** |  |  |
|**type** | **String** | The kind of finding, for example &#x60;api_key.wide_access&#x60;. |  |
|**source** | [**SourceEnum**](#SourceEnum) |  |  |
|**severity** | [**SeverityEnum**](#SeverityEnum) |  |  |
|**status** | [**StatusEnum**](#StatusEnum) |  |  |
|**title** | **String** |  |  |
|**why** | **String** | Why this kind of finding matters. |  [optional] |
|**watch** | **String** | What LumoAuth checks here. |  [optional] |
|**facts** | [**List&lt;AttentionFindingFactsInner&gt;**](AttentionFindingFactsInner.md) |  |  |
|**subject** | [**AttentionFindingSubject**](AttentionFindingSubject.md) |  |  [optional] |
|**occurrences** | **Integer** |  |  [optional] |
|**drill** | **Boolean** | True for a finding that a practice drill raised. |  [optional] |
|**firstSeenAt** | **OffsetDateTime** |  |  [optional] |
|**lastSeenAt** | **OffsetDateTime** |  |  [optional] |
|**closedAt** | **OffsetDateTime** |  |  [optional] |
|**closedBy** | **String** |  |  [optional] |
|**resolution** | **String** | How the finding was closed, in words. |  [optional] |
|**mayAnswer** | **Boolean** | True when this caller may answer the open finding. |  [optional] |
|**fix** | [**NextStepCardSecondaryAction**](NextStepCardSecondaryAction.md) |  |  [optional] |
|**remedies** | [**List&lt;AttentionFindingRemediesInner&gt;**](AttentionFindingRemediesInner.md) |  |  |
|**portalUrl** | **URI** |  |  [optional] |



## Enum: SourceEnum

| Name | Value |
|---- | -----|
| EVENT | &quot;event&quot; |
| POSTURE | &quot;posture&quot; |
| BASELINE | &quot;baseline&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



## Enum: SeverityEnum

| Name | Value |
|---- | -----|
| CRITICAL | &quot;critical&quot; |
| HIGH | &quot;high&quot; |
| MEDIUM | &quot;medium&quot; |
| LOW | &quot;low&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



## Enum: StatusEnum

| Name | Value |
|---- | -----|
| OPEN | &quot;open&quot; |
| EXPECTED | &quot;expected&quot; |
| RESOLVED | &quot;resolved&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



