# McpServerRuntimeConfigResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**server_id** | **string** |  | [optional] [default to undefined]
**status** | **string** |  | [optional] [default to undefined]
**resource** | **string** |  | [optional] [default to undefined]
**require_dpop** | **boolean** |  | [optional] [default to undefined]
**scopes_supported** | **Array&lt;string&gt;** |  | [optional] [default to undefined]
**token_lifetime** | **number** |  | [optional] [default to undefined]
**checks** | [**McpServerRuntimeConfigResponseChecks**](McpServerRuntimeConfigResponseChecks.md) |  | [optional] [default to undefined]
**tool_policy** | [**McpServerRuntimeConfigResponseToolPolicy**](McpServerRuntimeConfigResponseToolPolicy.md) |  | [optional] [default to undefined]
**tool_pinning** | [**McpServerRuntimeConfigResponseToolPinning**](McpServerRuntimeConfigResponseToolPinning.md) |  | [optional] [default to undefined]
**tools** | **Array&lt;object&gt;** |  | [optional] [default to undefined]
**review_url** | **string** |  | [optional] [default to undefined]

## Example

```typescript
import { McpServerRuntimeConfigResponse } from '@lumoauth/api-client';

const instance: McpServerRuntimeConfigResponse = {
    server_id,
    status,
    resource,
    require_dpop,
    scopes_supported,
    token_lifetime,
    checks,
    tool_policy,
    tool_pinning,
    tools,
    review_url,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
