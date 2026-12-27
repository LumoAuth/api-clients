# UpdateUserRolesRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**roles** | **Array&lt;string&gt;** | The full list of role slugs. A slug that is no role of the organization refuses the request (400) and changes nothing. | [default to undefined]

## Example

```typescript
import { UpdateUserRolesRequest } from '@lumoauth/api-client';

const instance: UpdateUserRolesRequest = {
    roles,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
