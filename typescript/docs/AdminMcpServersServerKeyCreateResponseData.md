# AdminMcpServersServerKeyCreateResponseData


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**server_id** | **string** |  | [optional] [default to undefined]
**kid** | **string** | Key id: the first 16 hexadecimal characters of SHA-256 over the public key. | [optional] [default to undefined]
**server_key** | **string** | lmsk_…: the private key, shown once. null when you registered your own public key. | [optional] [default to undefined]
**keys** | **Array&lt;object&gt;** |  | [optional] [default to undefined]

## Example

```typescript
import { AdminMcpServersServerKeyCreateResponseData } from '@lumoauth/api-client';

const instance: AdminMcpServersServerKeyCreateResponseData = {
    server_id,
    kid,
    server_key,
    keys,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
