# UpdateUserGroupsRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**groups** | **Array&lt;string&gt;** | The full list of group slugs. A slug that is no group of the organization refuses the request (400) and changes nothing. | [default to undefined]

## Example

```typescript
import { UpdateUserGroupsRequest } from '@lumoauth/api-client';

const instance: UpdateUserGroupsRequest = {
    groups,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
