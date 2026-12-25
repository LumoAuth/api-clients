# LumoAuth.ApiClient.Model.JitPendingRequestResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**RequestId** | **string** |  | [optional] 
**AgentId** | **string** |  | [optional] 
**AgentName** | **string** |  | [optional] 
**Agent** | **Object** |  | [optional] 
**TaskId** | **string** |  | [optional] 
**AuthorizationDetails** | **Object** |  | [optional] 
**Justification** | **string** |  | [optional] 
**RiskLevel** | **string** |  | [optional] 
**OnBehalfOf** | **string** |  | [optional] 
**DelegationConsentRequired** | **bool** |  | [optional] 
**YourConsentRequired** | **bool** |  | [optional] 
**CanDecide** | **bool** | Whether an approve or deny by the caller would be accepted now. | [optional] 
**Reason** | **string** | Why the caller cannot decide the request; null when &#x60;can_decide&#x60; is true. | [optional] 
**ReasonDescription** | **string** |  | [optional] 
**RequestedTtl** | **int** |  | [optional] 
**CreatedAt** | **DateTime** |  | [optional] 
**ExpiresAt** | **DateTime** |  | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

