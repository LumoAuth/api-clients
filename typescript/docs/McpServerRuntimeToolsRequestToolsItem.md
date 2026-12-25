# McpServerRuntimeToolsRequestToolsItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**definition** | **object** | The tool as a tools/list result carries it: name, title, description, inputSchema, outputSchema, annotations. | [default to undefined]
**hash** | **string** | The hash that the server computed (sha256:…). LumoAuth computes its own. | [optional] [default to undefined]

## Example

```typescript
import { McpServerRuntimeToolsRequestToolsItem } from '@lumoauth/api-client';

const instance: McpServerRuntimeToolsRequestToolsItem = {
    definition,
    hash,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
