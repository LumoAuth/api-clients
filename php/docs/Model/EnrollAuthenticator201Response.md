# # EnrollAuthenticator201Response

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **string** |  | [optional]
**state** | **string** |  | [optional]
**otpauthUri** | **string** |  | [optional]
**secret** | **string** |  |
**secretGrouped** | **string** |  | [optional]
**qrDataUri** | **string** |  | [optional]
**expiresAt** | **\DateTime** |  | [optional]
**maskedPhone** | **string** |  |
**resendAfter** | **int** | Seconds until a new code may be requested | [optional]
**maskedEmail** | **string** |  |
**deepLink** | **string** | https://&lt;server&gt;/push-auth/enroll?d&#x3D;… — an Android App Link / iOS Universal Link that opens the authenticator app on a phone (falls back to a help page without it). | [optional]
**deepLinkAndroid** | **string** | Same link as an intent:// URL pinned to the Android app package, for pages served from this host (Chrome keeps same-site App Links in the browser). Null when it is not available. | [optional]
**activationCode** | **string** |  |
**publicKey** | **object** | WebAuthn PublicKeyCredentialCreationOptions |

[[Back to Model list]](../../README.md#models) [[Back to API list]](../../README.md#endpoints) [[Back to README]](../../README.md)
