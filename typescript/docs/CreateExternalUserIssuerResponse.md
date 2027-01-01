# CreateExternalUserIssuerResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | **object** | A registration: id, name, issuer, keySource (jwks, jwks_uri or metadata), jwks, jwksUri, audiences, authorizedParties, requiredClaims, agentIds, scopes, maxTokenAgeSeconds, tokenLifetimeSeconds, maxUsers, users (accounts created so far), displayClaim, enabled, createdAt, updatedAt. | [optional] [default to undefined]

## Example

```typescript
import { CreateExternalUserIssuerResponse } from '@lumoauth/api-client';

const instance: CreateExternalUserIssuerResponse = {
    data,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
