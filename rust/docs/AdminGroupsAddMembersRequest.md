# AdminGroupsAddMembersRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**user_id** | Option<[**uuid::Uuid**](uuid::Uuid.md)> | One user (or use userIds). | [optional]
**user_ids** | Option<**Vec<String>**> | Several users, by id or email. One that is no user of the organization refuses the request (400) and adds nobody. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


