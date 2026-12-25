# JitPendingRequestResponse

## Properties
Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**requestId** | **String** |  | [optional] 
**agentId** | **String** |  | [optional] 
**agentName** | **String** |  | [optional] 
**agent** | **AnyCodable** |  | [optional] 
**taskId** | **String** |  | [optional] 
**authorizationDetails** | **AnyCodable** |  | [optional] 
**justification** | **String** |  | [optional] 
**riskLevel** | **String** |  | [optional] 
**onBehalfOf** | **String** |  | [optional] 
**delegationConsentRequired** | **Bool** |  | [optional] 
**yourConsentRequired** | **Bool** |  | [optional] 
**canDecide** | **Bool** | Whether an approve or deny by the caller would be accepted now. | [optional] 
**reason** | **String** | Why the caller cannot decide the request; null when &#x60;can_decide&#x60; is true. | [optional] 
**reasonDescription** | **String** |  | [optional] 
**requestedTtl** | **Int** |  | [optional] 
**createdAt** | **Date** |  | [optional] 
**expiresAt** | **Date** |  | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


