# AdminMcpLocalServersReadyRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**resource_uri** | **string** | A loopback address: localhost, 127.0.0.1 or [::1]. | [default to undefined]
**name** | **string** | Name of a new server. Ignored when the address is registered already. | [optional] [default to undefined]
**tool_policy_presets** | **Array&lt;string&gt;** | Rules of a new server. Without it, tools that only read are open to everyone who can sign in. Ignored when the address is registered already. | [optional] [default to undefined]

## Example

```typescript
import { AdminMcpLocalServersReadyRequest } from '@lumoauth/api-client';

const instance: AdminMcpLocalServersReadyRequest = {
    resource_uri,
    name,
    tool_policy_presets,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
