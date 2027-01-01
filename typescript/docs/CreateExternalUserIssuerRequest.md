# CreateExternalUserIssuerRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **string** | A name for your own lists and the audit log, at most 100 characters. | [default to undefined]
**issuer** | **string** | The iss value of the tokens: an https address without query or fragment, at most 255 characters. It is compared with a token character for character and cannot be changed later. An issuer of LumoAuth itself is refused. | [default to undefined]
**jwks** | **object** | The public keys as a JSON Web Key Set (RSA and EC keys; a private or shared key is refused). Send null to use jwksUri or the metadata of the issuer instead. | [optional] [default to undefined]
**jwksUri** | **string** | The https address of the JSON Web Key Set. Used when jwks is null. When both are null the keys are read from the metadata of the issuer, and only when that document names the same issuer. | [optional] [default to undefined]
**audiences** | **Array&lt;string&gt;** | One to ten exact strings. The aud claim of a token must hold one of them. | [default to undefined]
**authorizedParties** | **Array&lt;string&gt;** | Exact strings. When the list is not empty, the azp claim of a token must be one of them. | [optional] [default to undefined]
**requiredClaims** | [**Array&lt;CreateExternalUserIssuerRequestRequiredClaimsItem&gt;**](CreateExternalUserIssuerRequestRequiredClaimsItem.md) | At most five pairs {\&quot;claim\&quot;: …, \&quot;value\&quot;: …}. A token must carry each claim with exactly this text value. | [optional] [default to undefined]
**agentIds** | **Array&lt;string&gt;** | The agents of this organization that may exchange a token of this issuer. An empty list means that no agent can. Each agent needs \&quot;Act on behalf of users\&quot; switched on before it is added. | [optional] [default to undefined]
**scopes** | **Array&lt;string&gt;** | One to one hundred scope values in the form resource:action, without wildcards. An agent gets a scope only when its own capabilities cover it and this list names it. You can list only scopes that you may give to an agent yourself. | [default to undefined]
**maxTokenAgeSeconds** | **number** | A token that was issued longer ago than this is refused: 60 to 3,600, default 600. | [optional] [default to undefined]
**tokenLifetimeSeconds** | **number** | The longest lifetime of a token that an agent gets: 60 to 3,600, default 900. | [optional] [default to undefined]
**maxUsers** | **number** | The most accounts that this registration may create: 1 to 100,000, default 1,000. | [optional] [default to undefined]
**displayClaim** | **string** | null (default), email, name or preferred_username: one claim that is kept as text beside the user, marked as stated by the identity provider. It is never used to find or link an account. | [optional] [default to undefined]
**enabled** | **boolean** | A JSON boolean. false: the token endpoint refuses every token of this issuer, and the tokens that agents hold for its users are ended. | [optional] [default to undefined]

## Example

```typescript
import { CreateExternalUserIssuerRequest } from '@lumoauth/api-client';

const instance: CreateExternalUserIssuerRequest = {
    name,
    issuer,
    jwks,
    jwksUri,
    audiences,
    authorizedParties,
    requiredClaims,
    agentIds,
    scopes,
    maxTokenAgeSeconds,
    tokenLifetimeSeconds,
    maxUsers,
    displayClaim,
    enabled,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
