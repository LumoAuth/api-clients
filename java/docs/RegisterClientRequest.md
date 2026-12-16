

# RegisterClientRequest


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**redirectUris** | **List&lt;String&gt;** |  |  [optional] |
|**clientName** | **String** |  |  [optional] |
|**grantTypes** | **List&lt;String&gt;** |  |  [optional] |
|**responseTypes** | **List&lt;String&gt;** |  |  [optional] |
|**tokenEndpointAuthMethod** | **String** |  |  [optional] |
|**scope** | **String** |  |  [optional] |
|**jwksUri** | **URI** |  |  [optional] |
|**jwks** | **Map&lt;String, Object&gt;** |  |  [optional] |
|**applicationType** | [**ApplicationTypeEnum**](#ApplicationTypeEnum) |  |  [optional] |
|**postLogoutRedirectUris** | **List&lt;String&gt;** |  |  [optional] |
|**backchannelLogoutUri** | **URI** |  |  [optional] |
|**frontchannelLogoutUri** | **URI** |  |  [optional] |
|**clientUri** | **URI** |  |  [optional] |
|**logoUri** | **URI** |  |  [optional] |
|**policyUri** | **URI** |  |  [optional] |
|**tosUri** | **URI** |  |  [optional] |
|**contacts** | **List&lt;String&gt;** |  |  [optional] |
|**authorizationDetailsTypes** | **List&lt;String&gt;** | RFC 9396 §10: the organization&#39;s authorization details types that the client will request. A type that the organization does not define is refused (invalid_client_metadata). Stored only for a registration made with an API key that holds admin:clients:register; any other registration gets none (an administrator adds them), and the response shows what was registered. |  [optional] |



## Enum: ApplicationTypeEnum

| Name | Value |
|---- | -----|
| WEB | &quot;web&quot; |
| NATIVE | &quot;native&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



