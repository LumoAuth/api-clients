

# AdminMcpServersToolsListResponse


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**data** | [**List&lt;AdminMcpServersToolsListResponseDataItem&gt;**](AdminMcpServersToolsListResponseDataItem.md) |  |  [optional] |
|**serverId** | **String** |  |  [optional] |
|**pinningMode** | [**PinningModeEnum**](#PinningModeEnum) |  |  [optional] |
|**kinds** | [**List&lt;AdminMcpServersToolsListResponseKindsItem&gt;**](AdminMcpServersToolsListResponseKindsItem.md) | The six kinds in the order of the LumoAuth Guard, with its label and sentence for each, word for word. |  [optional] |
|**baselineAt** | **OffsetDateTime** |  |  [optional] |
|**hashForm** | **String** |  |  [optional] |



## Enum: PinningModeEnum

| Name | Value |
|---- | -----|
| ENFORCE | &quot;enforce&quot; |
| RECORD | &quot;record&quot; |
| DEVELOP | &quot;develop&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



