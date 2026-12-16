

# AdminTetherRulesReplaceRequestListItem


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**id** | **String** |  |  [optional] |
|**name** | **String** |  |  |
|**effect** | [**EffectEnum**](#EffectEnum) |  |  |
|**enabled** | **Boolean** |  |  [optional] |
|**match** | **Map&lt;String, List&lt;String&gt;&gt;** | tools, capabilities, risks, commands, paths, mcp_servers, repos: lists of text. Every list that is sent must match. |  |
|**message** | **String** |  |  [optional] |



## Enum: EffectEnum

| Name | Value |
|---- | -----|
| ALLOW | &quot;allow&quot; |
| DENY | &quot;deny&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



