# StartAgentEnrollmentResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**enrollment_code** | **String** | 43 characters, secret: only the poll needs it. | 
**user_code** | **String** |  | 
**verification_uri** | **String** |  | 
**verification_uri_complete** | **String** |  | 
**key_fingerprint** | **String** | First 16 characters of the RFC 7638 thumbprint of the key, in groups of four. | 
**pre_ticked** | Option<**i32**> | How many of the capabilities are ticked when the approval page opens: the ones sent with checked that LumoAuth reads as a plain read. | [optional]
**expires_in** | **i32** |  | 
**interval** | **i32** |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


