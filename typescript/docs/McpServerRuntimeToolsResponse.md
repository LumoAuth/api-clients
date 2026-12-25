# McpServerRuntimeToolsResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**mode** | **string** |  | [optional] [default to undefined]
**baseline_created** | **boolean** |  | [optional] [default to undefined]
**tools** | [**Array&lt;McpServerRuntimeToolsResponseToolsItem&gt;**](McpServerRuntimeToolsResponseToolsItem.md) |  | [optional] [default to undefined]
**rejected** | **Array&lt;object&gt;** |  | [optional] [default to undefined]
**review_url** | **string** |  | [optional] [default to undefined]

## Example

```typescript
import { McpServerRuntimeToolsResponse } from '@lumoauth/api-client';

const instance: McpServerRuntimeToolsResponse = {
    mode,
    baseline_created,
    tools,
    rejected,
    review_url,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
