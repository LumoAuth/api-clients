# LumoAuth.ApiClient.Model.AdminAgentsGenerateTokenResponseData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**AccessToken** | **string** |  | [optional] 
**TokenType** | **string** | &#x60;DPoP&#x60; when the token is bound to a key (&#x60;dpopJkt&#x60; was sent): send it as &#x60;Authorization: DPoP &lt;token&gt;&#x60; with a proof. | [optional] 
**ExpiresIn** | **int** |  | [optional] 
**DpopJkt** | **string** | The key thumbprint the token is bound to (&#x60;cnf.jkt&#x60;), or null for a bearer token. | [optional] 
**Jti** | **string** | The token id. Written to the agent.token_issued audit event; the kill switch and a capability reduction deny-list it. | [optional] 
**Scopes** | **List&lt;string&gt;** |  | [optional] 
**Resource** | **string** | The MCP server the token is bound to, when &#x60;resource&#x60; was sent. | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

