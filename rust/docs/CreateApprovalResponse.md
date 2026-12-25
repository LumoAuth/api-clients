# CreateApprovalResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**approval_token** | Option<**String**> |  | [optional]
**status** | Option<**String**> |  | [optional]
**expires_at** | Option<**String**> |  | [optional]
**task_id** | Option<**String**> |  | [optional]
**impact** | Option<**String**> |  | [optional]
**delivery** | Option<**Vec<String>**> | Where the request went: `push` (the LumoAuth app), `slack`, `discord`, `inbox` (the owner's approvals inbox in the portal; only for a request without on_behalf_of). | [optional]
**approval_url** | Option<**String**> | Only for a request without on_behalf_of: the page where the owner answers after signing in. The address carries no credential; show it to the person who runs the agent. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


