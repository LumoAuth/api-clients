# LumoAuth.ApiClient.Model.StartAgentEnrollmentResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**EnrollmentCode** | **string** | 43 characters, secret: only the poll needs it. | 
**UserCode** | **string** |  | 
**VerificationUri** | **string** |  | 
**VerificationUriComplete** | **string** |  | 
**KeyFingerprint** | **string** | First 16 characters of the RFC 7638 thumbprint of the key, in groups of four. | 
**PreTicked** | **int** | How many of the capabilities are ticked when the approval page opens: the ones sent with checked that LumoAuth reads as a plain read. | [optional] 
**ExpiresIn** | **int** |  | 
**Interval** | **int** |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

