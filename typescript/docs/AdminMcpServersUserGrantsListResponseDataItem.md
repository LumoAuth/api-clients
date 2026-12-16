# AdminMcpServersUserGrantsListResponseDataItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**user_id** | **string** |  | [optional] [default to undefined]
**all_tools** | **boolean** | The user may call every tool of the server. | [optional] [default to undefined]
**tools** | **Array&lt;string&gt;** | Tools granted one by one. | [optional] [default to undefined]

## Example

```typescript
import { AdminMcpServersUserGrantsListResponseDataItem } from '@lumoauth/api-client';

const instance: AdminMcpServersUserGrantsListResponseDataItem = {
    user_id,
    all_tools,
    tools,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
