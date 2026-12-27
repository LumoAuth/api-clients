# AdminSessionsRevokeAllResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**message** | **string** |  | [optional] [default to undefined]
**revokedSessions** | **number** |  | [optional] [default to undefined]
**skippedUserCount** | **number** | Users who stay signed in, because they hold a permission that the caller does not hold. | [optional] [default to undefined]
**skippedUserIds** | **Array&lt;string&gt;** | Ids of these users, at most 100. | [optional] [default to undefined]

## Example

```typescript
import { AdminSessionsRevokeAllResponse } from '@lumoauth/api-client';

const instance: AdminSessionsRevokeAllResponse = {
    message,
    revokedSessions,
    skippedUserCount,
    skippedUserIds,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
