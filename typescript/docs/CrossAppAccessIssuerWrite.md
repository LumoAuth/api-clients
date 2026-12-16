# CrossAppAccessIssuerWrite

Fields of POST /admin/cross-app-access/trusted-issuers (issuer is required there) and PATCH /admin/cross-app-access/trusted-issuers/{issuerId} (only the fields that are sent change). An unknown field is refused.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**issuer** | **string** | https issuer URL, as in the iss claim. Unique in the organization. | [optional] [default to undefined]
**jwksUri** | **string** | https address of the provider\&#39;s public keys, publicly reachable. | [optional] [default to undefined]
**allowedClientId** | **string** | client_id of a confidential client of the organization. | [optional] [default to undefined]
**allowedRedeemingClientIds** | **Array&lt;string&gt;** |  | [optional] [default to undefined]
**enabled** | **boolean** |  | [optional] [default to true]

## Example

```typescript
import { CrossAppAccessIssuerWrite } from '@lumoauth/api-client';

const instance: CrossAppAccessIssuerWrite = {
    issuer,
    jwksUri,
    allowedClientId,
    allowedRedeemingClientIds,
    enabled,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
