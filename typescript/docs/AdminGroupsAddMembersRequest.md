# AdminGroupsAddMembersRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**userId** | **string** | One user (or use userIds). | [optional] [default to undefined]
**userIds** | **Array&lt;string&gt;** | Several users, by id or email. One that is no user of the organization refuses the request (400) and adds nobody. | [optional] [default to undefined]

## Example

```typescript
import { AdminGroupsAddMembersRequest } from '@lumoauth/api-client';

const instance: AdminGroupsAddMembersRequest = {
    userId,
    userIds,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
