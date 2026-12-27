# AdminSessionsRevokeAllResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**message** | Option<**String**> |  | [optional]
**revoked_sessions** | Option<**i32**> |  | [optional]
**skipped_user_count** | Option<**i32**> | Users who stay signed in, because they hold a permission that the caller does not hold. | [optional]
**skipped_user_ids** | Option<[**Vec<uuid::Uuid>**](uuid::Uuid.md)> | Ids of these users, at most 100. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


