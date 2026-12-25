# CreateApprovalRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**task_id** | Option<**String**> | Agent task identifier (<=128 chars). | [optional]
**reason** | Option<**String**> | Human-readable action description (<=480 chars). | [optional]
**impact** | Option<**String**> | One of low, medium, high, critical. | [optional]
**on_behalf_of** | Option<**String**> | Leave it out (or send null) to ask the agent's own owner: that form is on every plan, needs no delegation switch, always waits in the owner's approvals inbox in the portal, and counts against the plan's monthly agent approvals. A user id or email asks that user instead and needs \"May act on behalf of users\" on the agent, also when it names the owner. A request for the owner also goes to the owner's LumoAuth app and to the organization's Slack and Discord approval channels that have agent approvals switched on. | [optional]
**expires_in** | Option<**i32**> | Seconds the person has to answer (60-600, default 120). An integer outside the range is clamped. | [optional][default to 120]
**authorization_details** | Option<[**models::CreateApprovalRequestAuthorizationDetails**](CreateApprovalRequestAuthorizationDetails.md)> |  | [optional]
**meta** | Option<[**models::CreateApprovalRequestMeta**](CreateApprovalRequestMeta.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


