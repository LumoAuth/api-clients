# AdminAgentsGenerateTokenRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**expires_in** | Option<**i32**> | Token lifetime in seconds. Default 3600, minimum 60, at most 86400 (24 hours). Above 3600 only together with `resource`: a long-lived token is always bound to one MCP server, never to the organization API. | [optional]
**scopes** | Option<**Vec<String>**> | Optional subset of the agent's capabilities to carry in the token. Omit for all of them; a scope the agent does not have is rejected with 400. | [optional]
**resource** | Option<**String**> | Optional resource URI of an active MCP server of this organization. The token is then audience-bound to that server (and no longer works on the LumoAuth API) and lives at most the server's token lifetime. A server that requires DPoP needs `dpopJkt` too. | [optional]
**dpop_jkt** | Option<**String**> | Optional. The RFC 7638 SHA-256 thumbprint of the public JWK of the key that will present the token. The token then carries it as `cnf.jkt` (RFC 9449), `tokenType` is `DPoP`, and every request with the token needs a DPoP proof signed with that key. Required for an agent that only takes DPoP-bound tokens and for an MCP server that requires DPoP. The spelling `dpop_jkt` is accepted too. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


