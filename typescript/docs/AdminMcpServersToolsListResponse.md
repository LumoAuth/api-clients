# AdminMcpServersToolsListResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | [**Array&lt;AdminMcpServersToolsListResponseDataItem&gt;**](AdminMcpServersToolsListResponseDataItem.md) |  | [optional] [default to undefined]
**server_id** | **string** |  | [optional] [default to undefined]
**pinning_mode** | **string** |  | [optional] [default to undefined]
**kinds** | [**Array&lt;AdminMcpServersToolsListResponseKindsItem&gt;**](AdminMcpServersToolsListResponseKindsItem.md) | The six kinds in the order of the LumoAuth Guard, with its label and sentence for each, word for word. | [optional] [default to undefined]
**baseline_at** | **string** |  | [optional] [default to undefined]
**hash_form** | **string** |  | [optional] [default to undefined]

## Example

```typescript
import { AdminMcpServersToolsListResponse } from '@lumoauth/api-client';

const instance: AdminMcpServersToolsListResponse = {
    data,
    server_id,
    pinning_mode,
    kinds,
    baseline_at,
    hash_form,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
