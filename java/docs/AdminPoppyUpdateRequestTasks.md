

# AdminPoppyUpdateRequestTasks


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**mode** | [**ModeEnum**](#ModeEnum) |  |  [optional] |
|**endpoint** | **URI** |  |  [optional] |
|**excludedTasks** | **List&lt;Map&lt;String, Object&gt;&gt;** |  |  [optional] |
|**feedback** | [**FeedbackEnum**](#FeedbackEnum) |  |  [optional] |
|**feedbackEndpoint** | **URI** |  |  [optional] |
|**skillIndex** | **Map&lt;String, Object&gt;** |  |  [optional] |



## Enum: ModeEnum

| Name | Value |
|---- | -----|
| OFF | &quot;off&quot; |
| HOSTED | &quot;hosted&quot; |
| EXTERNAL | &quot;external&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



## Enum: FeedbackEnum

| Name | Value |
|---- | -----|
| OFF | &quot;off&quot; |
| HOSTED | &quot;hosted&quot; |
| EXTERNAL | &quot;external&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



