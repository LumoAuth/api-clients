# CheckExternalUserTokenRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**token** | **string** | The token that your identity provider issued. | [default to undefined]
**registrationId** | **number** | The registration to check against. Without it the registration is found by the iss claim of the token. | [optional] [default to undefined]

## Example

```typescript
import { CheckExternalUserTokenRequest } from '@lumoauth/api-client';

const instance: CheckExternalUserTokenRequest = {
    token,
    registrationId,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
