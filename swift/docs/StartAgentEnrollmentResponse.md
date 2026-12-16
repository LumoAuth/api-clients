# StartAgentEnrollmentResponse

## Properties
Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**enrollmentCode** | **String** | 43 characters, secret: only the poll needs it. | 
**userCode** | **String** |  | 
**verificationUri** | **String** |  | 
**verificationUriComplete** | **String** |  | 
**keyFingerprint** | **String** | First 16 characters of the RFC 7638 thumbprint of the key, in groups of four. | 
**preTicked** | **Int** | How many of the capabilities are ticked when the approval page opens: the ones sent with checked that LumoAuth reads as a plain read. | [optional] 
**expiresIn** | **Int** |  | 
**interval** | **Int** |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


