

# NextStepCard


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**key** | **String** | Stable name of the card. Use it to tell cards apart between calls. |  |
|**kind** | [**KindEnum**](#KindEnum) |  |  |
|**title** | **String** |  |  |
|**body** | **String** |  |  |
|**cause** | **String** | Why LumoAuth refused the request. |  [optional] |
|**fix** | **String** | What to change. |  [optional] |
|**facts** | [**List&lt;NextStepCardFactsInner&gt;**](NextStepCardFactsInner.md) |  |  |
|**action** | [**NextStepCardAction**](NextStepCardAction.md) |  |  [optional] |
|**secondaryAction** | [**NextStepCardSecondaryAction**](NextStepCardSecondaryAction.md) |  |  [optional] |
|**docsUrl** | **URI** |  |  [optional] |
|**subject** | [**NextStepCardSubject**](NextStepCardSubject.md) |  |  [optional] |
|**at** | **OffsetDateTime** |  |  [optional] |



## Enum: KindEnum

| Name | Value |
|---- | -----|
| BROKEN | &quot;broken&quot; |
| REFUSED | &quot;refused&quot; |
| UNUSED | &quot;unused&quot; |
| OPENED | &quot;opened&quot; |
| FOLLOW_ON | &quot;follow_on&quot; |
| BASIC | &quot;basic&quot; |
| QUEST | &quot;quest&quot; |
| START | &quot;start&quot; |
| STAGE | &quot;stage&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



