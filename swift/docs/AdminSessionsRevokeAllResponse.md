# AdminSessionsRevokeAllResponse

## Properties
Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**message** | **String** |  | [optional] 
**revokedSessions** | **Int** |  | [optional] 
**skippedUserCount** | **Int** | Users who stay signed in, because they hold a permission that the caller does not hold. | [optional] 
**skippedUserIds** | **[UUID]** | Ids of these users, at most 100. | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


