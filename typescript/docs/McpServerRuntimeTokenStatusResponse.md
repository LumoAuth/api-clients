# McpServerRuntimeTokenStatusResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**active** | **boolean** |  | [optional] [default to undefined]
**exp** | **number** | Expiry of the token (Unix time), when active. | [optional] [default to undefined]
**reason** | **string** | Why the token is not active. | [optional] [default to undefined]

## Example

```typescript
import { McpServerRuntimeTokenStatusResponse } from '@lumoauth/api-client';

const instance: McpServerRuntimeTokenStatusResponse = {
    active,
    exp,
    reason,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
