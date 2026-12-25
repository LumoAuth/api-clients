

# McpServerRuntimeToolsResponseToolsItem


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**name** | **String** |  |  [optional] |
|**hash** | **String** |  |  [optional] |
|**approvedHash** | **String** |  |  [optional] |
|**approved** | **Boolean** |  |  [optional] |
|**grantable** | **Boolean** | Only present, as false, for a tool whose name is longer than 80 bytes of UTF-8 or holds \&quot;/\&quot;, \&quot;:\&quot;, \&quot;#\&quot; or \&quot;*\&quot;. LumoAuth records such a tool and never approves or grants it. |  [optional] |
|**notGrantableReason** | [**NotGrantableReasonEnum**](#NotGrantableReasonEnum) |  |  [optional] |
|**message** | **String** |  |  [optional] |



## Enum: NotGrantableReasonEnum

| Name | Value |
|---- | -----|
| NAME_TOO_LONG | &quot;name_too_long&quot; |
| NAME_HAS_RESERVED_CHARACTER | &quot;name_has_reserved_character&quot; |
| NAME_HAS_CONTROL_CHARACTER | &quot;name_has_control_character&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



