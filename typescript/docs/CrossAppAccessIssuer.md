# CrossAppAccessIssuer

An external identity provider whose identity assertions the organization accepts.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **number** |  | [default to undefined]
**issuer** | **string** |  | [default to undefined]
**jwksUri** | **string** | null &#x3D; found through the issuer\&#39;s metadata. | [default to undefined]
**allowedClientId** | **string** | Only assertions that name this client_id are accepted. | [default to undefined]
**allowedRedeemingClientIds** | **Array&lt;string&gt;** | The clients that may redeem; [] &#x3D; every client with redemption on. | [default to undefined]
**subjectMappingStrategy** | **string** | How the person of an assertion is found: email &#x3D; by verified email address. | [readonly] [default to undefined]
**enabled** | **boolean** |  | [default to undefined]
**createdAt** | **string** |  | [default to undefined]

## Example

```typescript
import { CrossAppAccessIssuer } from '@lumoauth/api-client';

const instance: CrossAppAccessIssuer = {
    id,
    issuer,
    jwksUri,
    allowedClientId,
    allowedRedeemingClientIds,
    subjectMappingStrategy,
    enabled,
    createdAt,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
