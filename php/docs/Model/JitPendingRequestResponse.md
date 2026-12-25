# # JitPendingRequestResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**requestId** | **string** |  | [optional]
**agentId** | **string** |  | [optional]
**agentName** | **string** |  | [optional]
**agent** | **object** |  | [optional]
**taskId** | **string** |  | [optional]
**authorizationDetails** | **object** |  | [optional]
**justification** | **string** |  | [optional]
**riskLevel** | **string** |  | [optional]
**onBehalfOf** | **string** |  | [optional]
**delegationConsentRequired** | **bool** |  | [optional]
**yourConsentRequired** | **bool** |  | [optional]
**canDecide** | **bool** | Whether an approve or deny by the caller would be accepted now. | [optional]
**reason** | **string** | Why the caller cannot decide the request; null when &#x60;can_decide&#x60; is true. | [optional]
**reasonDescription** | **string** |  | [optional]
**requestedTtl** | **int** |  | [optional]
**createdAt** | **\DateTime** |  | [optional]
**expiresAt** | **\DateTime** |  | [optional]

[[Back to Model list]](../../README.md#models) [[Back to API list]](../../README.md#endpoints) [[Back to README]](../../README.md)
