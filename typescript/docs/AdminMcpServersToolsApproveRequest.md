# AdminMcpServersToolsApproveRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**tools** | [**Array&lt;AdminMcpServersToolsApproveRequestToolsItem&gt;**](AdminMcpServersToolsApproveRequestToolsItem.md) |  | [optional] [default to undefined]
**all** | **boolean** | Approve every waiting definition. Needs &#x60;waiting_version&#x60;. Use &#x60;tools&#x60; or &#x60;all&#x60;, not both. | [optional] [default to undefined]
**waiting_version** | **string** | With &#x60;all&#x60;: the &#x60;waiting_version&#x60; of the tool list that was reviewed. | [optional] [default to undefined]

## Example

```typescript
import { AdminMcpServersToolsApproveRequest } from '@lumoauth/api-client';

const instance: AdminMcpServersToolsApproveRequest = {
    tools,
    all,
    waiting_version,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
