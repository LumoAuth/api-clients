# CreateClientResponseData

## Properties
Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **Int** |  | 
**clientId** | **String** |  | 
**name** | **String** |  | 
**isConfidential** | **Bool** |  | 
**isPublic** | **Bool** |  | 
**isActive** | **Bool** |  | 
**requiresPkce** | **Bool** |  | 
**createdAt** | **Date** |  | 
**redirectUris** | **[String]** | Detailed responses only | [optional] 
**scopes** | **[String]** | Detailed responses only | [optional] 
**grantTypes** | **[String]** | Detailed responses only | [optional] 
**cibaEnabled** | **Bool** | Detailed responses only. Whether the client may use CIBA (backchannel authentication). | [optional] 
**allowedOrigins** | **[String]** | Detailed responses only. Browser CORS origins (scheme://host[:port]). | [optional] 
**postLogoutRedirectUris** | **[String]** | Detailed responses only. Addresses that the end-session endpoint may return to. | [optional] 
**frontchannelLogoutUri** | **String** | Detailed responses only. OIDC Front-Channel Logout address. | [optional] 
**backchannelLogoutUri** | **String** | Detailed responses only. OIDC Back-Channel Logout address. | [optional] 
**gdprWebhookUrl** | **String** | Detailed responses only. Address that receives the notices about privacy requests of the client&#39;s users. | [optional] 
**gdprContactEmail** | **String** | Detailed responses only. Mailbox for the same notices, used when gdprWebhookUrl is not set. | [optional] 
**accessTokenFormat** | **String** | Detailed responses only. Format of the access tokens that the client receives. | [optional] 
**tokenEndpointAuthMethod** | **String** | Detailed responses only. | [optional] 
**jwksUri** | **String** | Detailed responses only. https address of the client&#39;s public keys. | [optional] 
**jwks** | **[String: AnyCodable]** | Detailed responses only. The client&#39;s public keys, inline. | [optional] 
**fapiMode** | **String** | Detailed responses only. FAPI 2.0 security profile. | [optional] 
**requirePar** | **Bool** | Detailed responses only. The stored switch; a FAPI profile requires PAR whatever it says. | [optional] 
**dpopBoundAccessTokens** | **Bool** | Detailed responses only. The stored switch; a FAPI profile requires DPoP whatever it says. | [optional] 
**attestationBasedAuthEnabled** | **Bool** | Detailed responses only. | [optional] 
**attesterIssuer** | **String** | Detailed responses only. | [optional] 
**attesterJwksUri** | **String** | Detailed responses only. | [optional] 
**tokenExchangeEnabled** | **Bool** | Detailed responses only. Whether the client may use token exchange (RFC 8693). | [optional] 
**audienceUris** | **[String]** | Detailed responses only. Resource indicators (RFC 8707) that the client may request; [] &#x3D; any. | [optional] 
**authorizationDetailsTypes** | **[String]** | Detailed responses only. The organization&#39;s authorization details types that the client may request (RFC 9396 authorization_details_types). | [optional] 
**secret** | **String** | Plaintext client secret — returned only once, never retrievable again. Absent for a public client | [optional] 
**note** | **String** |  | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


