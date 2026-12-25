# LumoAuth.ApiClient.Model.CreateApprovalRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**TaskId** | **string** | Agent task identifier (&lt;&#x3D;128 chars). | [optional] 
**Reason** | **string** | Human-readable action description (&lt;&#x3D;480 chars). | [optional] 
**Impact** | **string** | One of low, medium, high, critical. | [optional] 
**OnBehalfOf** | **string** | Leave it out (or send null) to ask the agent&#39;s own owner: that form is on every plan, needs no delegation switch, always waits in the owner&#39;s approvals inbox in the portal, and counts against the plan&#39;s monthly agent approvals. A user id or email asks that user instead and needs \&quot;May act on behalf of users\&quot; on the agent, also when it names the owner. A request for the owner also goes to the owner&#39;s LumoAuth app and to the organization&#39;s Slack and Discord approval channels that have agent approvals switched on. | [optional] 
**ExpiresIn** | **int** | Seconds the person has to answer (60-600, default 120). An integer outside the range is clamped. | [optional] [default to 120]
**AuthorizationDetails** | [**CreateApprovalRequestAuthorizationDetails**](CreateApprovalRequestAuthorizationDetails.md) |  | [optional] 
**Meta** | [**CreateApprovalRequestMeta**](CreateApprovalRequestMeta.md) |  | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

