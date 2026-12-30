

# AdminMcpLocalServersReadyRequest


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**resourceUri** | **URI** | A loopback address: localhost, 127.0.0.1 or [::1]. |  |
|**name** | **String** | Name of a new server. Ignored when the address is registered already. |  [optional] |
|**toolPolicyPresets** | [**List&lt;ToolPolicyPresetsEnum&gt;**](#List&lt;ToolPolicyPresetsEnum&gt;) | Rules of a new server. Without it, tools that only read are open to everyone who can sign in. Ignored when the address is registered already. |  [optional] |



## Enum: List&lt;ToolPolicyPresetsEnum&gt;

| Name | Value |
|---- | -----|
| READ_EVERYONE | &quot;read_everyone&quot; |
| WRITES_ASK | &quot;writes_ask&quot; |
| BLOCK_DESTRUCTIVE | &quot;block_destructive&quot; |
| BLOCK_ADMIN | &quot;block_admin&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



