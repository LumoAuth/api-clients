# AdminAgentsGenerateTokenResponseData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**access_token** | Option<**String**> |  | [optional]
**token_type** | Option<**String**> | `DPoP` when the token is bound to a key (`dpopJkt` was sent): send it as `Authorization: DPoP <token>` with a proof. | [optional]
**expires_in** | Option<**i32**> |  | [optional]
**dpop_jkt** | Option<**String**> | The key thumbprint the token is bound to (`cnf.jkt`), or null for a bearer token. | [optional]
**jti** | Option<**String**> | The token id. Written to the agent.token_issued audit event; the kill switch and a capability reduction deny-list it. | [optional]
**scopes** | Option<**Vec<String>**> |  | [optional]
**resource** | Option<**String**> | The MCP server the token is bound to, when `resource` was sent. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


