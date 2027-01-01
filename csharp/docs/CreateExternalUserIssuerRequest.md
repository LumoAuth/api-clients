# LumoAuth.ApiClient.Model.CreateExternalUserIssuerRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Name** | **string** | A name for your own lists and the audit log, at most 100 characters. | 
**Issuer** | **string** | The iss value of the tokens: an https address without query or fragment, at most 255 characters. It is compared with a token character for character and cannot be changed later. An issuer of LumoAuth itself is refused. | 
**Jwks** | **Object** | The public keys as a JSON Web Key Set (RSA and EC keys; a private or shared key is refused). Send null to use jwksUri or the metadata of the issuer instead. | [optional] 
**JwksUri** | **string** | The https address of the JSON Web Key Set. Used when jwks is null. When both are null the keys are read from the metadata of the issuer, and only when that document names the same issuer. | [optional] 
**Audiences** | **List&lt;string&gt;** | One to ten exact strings. The aud claim of a token must hold one of them. | 
**AuthorizedParties** | **List&lt;string&gt;** | Exact strings. When the list is not empty, the azp claim of a token must be one of them. | [optional] 
**RequiredClaims** | [**List&lt;CreateExternalUserIssuerRequestRequiredClaimsItem&gt;**](CreateExternalUserIssuerRequestRequiredClaimsItem.md) | At most five pairs {\&quot;claim\&quot;: …, \&quot;value\&quot;: …}. A token must carry each claim with exactly this text value. | [optional] 
**AgentIds** | **List&lt;string&gt;** | The agents of this organization that may exchange a token of this issuer. An empty list means that no agent can. Each agent needs \&quot;Act on behalf of users\&quot; switched on before it is added. | [optional] 
**Scopes** | **List&lt;string&gt;** | One to one hundred scope values in the form resource:action, without wildcards. An agent gets a scope only when its own capabilities cover it and this list names it. You can list only scopes that you may give to an agent yourself. | 
**MaxTokenAgeSeconds** | **int** | A token that was issued longer ago than this is refused: 60 to 3,600, default 600. | [optional] 
**TokenLifetimeSeconds** | **int** | The longest lifetime of a token that an agent gets: 60 to 3,600, default 900. | [optional] 
**MaxUsers** | **int** | The most accounts that this registration may create: 1 to 100,000, default 1,000. | [optional] 
**DisplayClaim** | **string** | null (default), email, name or preferred_username: one claim that is kept as text beside the user, marked as stated by the identity provider. It is never used to find or link an account. | [optional] 
**Enabled** | **bool** | A JSON boolean. false: the token endpoint refuses every token of this issuer, and the tokens that agents hold for its users are ended. | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

