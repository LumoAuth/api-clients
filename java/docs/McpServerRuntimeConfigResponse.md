

# McpServerRuntimeConfigResponse


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**serverId** | **String** |  |  [optional] |
|**status** | [**StatusEnum**](#StatusEnum) |  |  [optional] |
|**resource** | **String** |  |  [optional] |
|**requireDpop** | **Boolean** |  |  [optional] |
|**scopesSupported** | **List&lt;String&gt;** |  |  [optional] |
|**tokenLifetime** | **Integer** |  |  [optional] |
|**checks** | [**McpServerRuntimeConfigResponseChecks**](McpServerRuntimeConfigResponseChecks.md) |  |  [optional] |
|**toolPolicy** | [**McpServerRuntimeConfigResponseToolPolicy**](McpServerRuntimeConfigResponseToolPolicy.md) |  |  [optional] |
|**toolPinning** | [**McpServerRuntimeConfigResponseToolPinning**](McpServerRuntimeConfigResponseToolPinning.md) |  |  [optional] |
|**tools** | **List&lt;Object&gt;** |  |  [optional] |
|**reviewUrl** | **String** |  |  [optional] |



## Enum: StatusEnum

| Name | Value |
|---- | -----|
| ACTIVE | &quot;active&quot; |
| INACTIVE | &quot;inactive&quot; |
| SUSPENDED | &quot;suspended&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



