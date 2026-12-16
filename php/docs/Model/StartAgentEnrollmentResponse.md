# # StartAgentEnrollmentResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**enrollmentCode** | **string** | 43 characters, secret: only the poll needs it. |
**userCode** | **string** |  |
**verificationUri** | **string** |  |
**verificationUriComplete** | **string** |  |
**keyFingerprint** | **string** | First 16 characters of the RFC 7638 thumbprint of the key, in groups of four. |
**preTicked** | **int** | How many of the capabilities are ticked when the approval page opens: the ones sent with checked that LumoAuth reads as a plain read. | [optional]
**expiresIn** | **int** |  |
**interval** | **int** |  |

[[Back to Model list]](../../README.md#models) [[Back to API list]](../../README.md#endpoints) [[Back to README]](../../README.md)
