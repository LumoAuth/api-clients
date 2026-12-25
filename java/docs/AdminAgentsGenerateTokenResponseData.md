

# AdminAgentsGenerateTokenResponseData


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**accessToken** | **String** |  |  [optional] |
|**tokenType** | [**TokenTypeEnum**](#TokenTypeEnum) | &#x60;DPoP&#x60; when the token is bound to a key (&#x60;dpopJkt&#x60; was sent): send it as &#x60;Authorization: DPoP &lt;token&gt;&#x60; with a proof. |  [optional] |
|**expiresIn** | **Integer** |  |  [optional] |
|**dpopJkt** | **String** | The key thumbprint the token is bound to (&#x60;cnf.jkt&#x60;), or null for a bearer token. |  [optional] |
|**jti** | **String** | The token id. Written to the agent.token_issued audit event; the kill switch and a capability reduction deny-list it. |  [optional] |
|**scopes** | **List&lt;String&gt;** |  |  [optional] |
|**resource** | **String** | The MCP server the token is bound to, when &#x60;resource&#x60; was sent. |  [optional] |



## Enum: TokenTypeEnum

| Name | Value |
|---- | -----|
| BEARER | &quot;Bearer&quot; |
| DPO_P | &quot;DPoP&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



