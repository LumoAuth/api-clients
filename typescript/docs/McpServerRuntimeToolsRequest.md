# McpServerRuntimeToolsRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**tools** | [**Array&lt;McpServerRuntimeToolsRequestToolsItem&gt;**](McpServerRuntimeToolsRequestToolsItem.md) |  | [default to undefined]
**complete** | **boolean** | Whether the list is every tool that the server serves. Default true. | [optional] [default to undefined]
**client** | [**McpServerRuntimeToolsRequestClient**](McpServerRuntimeToolsRequestClient.md) |  | [optional] [default to undefined]

## Example

```typescript
import { McpServerRuntimeToolsRequest } from '@lumoauth/api-client';

const instance: McpServerRuntimeToolsRequest = {
    tools,
    complete,
    client,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
