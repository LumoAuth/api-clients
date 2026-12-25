# OauthCliClientMetadataResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**client_id** | **string** | The address of this document. | [optional] [default to undefined]
**client_name** | **string** |  | [optional] [default to undefined]
**application_type** | **string** |  | [optional] [default to undefined]
**redirect_uris** | **Array&lt;string&gt;** | Loopback addresses; the tool listens on a port that the system picks. | [optional] [default to undefined]
**grant_types** | **Array&lt;string&gt;** |  | [optional] [default to undefined]
**response_types** | **Array&lt;string&gt;** |  | [optional] [default to undefined]
**token_endpoint_auth_method** | **string** |  | [optional] [default to undefined]

## Example

```typescript
import { OauthCliClientMetadataResponse } from '@lumoauth/api-client';

const instance: OauthCliClientMetadataResponse = {
    client_id,
    client_name,
    application_type,
    redirect_uris,
    grant_types,
    response_types,
    token_endpoint_auth_method,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
