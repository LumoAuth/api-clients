# AttentionFindingRemediesInnerApi

The Admin API route that does this remedy. Null when only the portal offers it.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**route** | **string** |  | [optional] [default to undefined]
**method** | **string** |  | [optional] [default to undefined]
**path** | **string** |  | [optional] [default to undefined]
**tool** | **string** | The tool of the LumoAuth MCP server for the same route. | [optional] [default to undefined]

## Example

```typescript
import { AttentionFindingRemediesInnerApi } from '@lumoauth/api-client';

const instance: AttentionFindingRemediesInnerApi = {
    route,
    method,
    path,
    tool,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
