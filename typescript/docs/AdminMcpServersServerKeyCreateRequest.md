# AdminMcpServersServerKeyCreateRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**public_key** | **string** | Optional. The base64url form of the 32 raw bytes of an Ed25519 public key that you created. LumoAuth then returns no private key. | [optional] [default to undefined]

## Example

```typescript
import { AdminMcpServersServerKeyCreateRequest } from '@lumoauth/api-client';

const instance: AdminMcpServersServerKeyCreateRequest = {
    public_key,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
