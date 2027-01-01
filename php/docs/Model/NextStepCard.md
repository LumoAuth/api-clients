# # NextStepCard

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**key** | **string** | Stable name of the card. Use it to tell cards apart between calls. |
**kind** | **string** |  |
**title** | **string** |  |
**body** | **string** |  |
**cause** | **string** | Why LumoAuth refused the request. | [optional]
**fix** | **string** | What to change. | [optional]
**facts** | [**\LumoAuth\ApiClient\Model\NextStepCardFactsInner[]**](NextStepCardFactsInner.md) |  |
**action** | [**\LumoAuth\ApiClient\Model\NextStepCardAction**](NextStepCardAction.md) |  | [optional]
**secondaryAction** | [**\LumoAuth\ApiClient\Model\NextStepCardSecondaryAction**](NextStepCardSecondaryAction.md) |  | [optional]
**docsUrl** | **string** |  | [optional]
**subject** | [**\LumoAuth\ApiClient\Model\NextStepCardSubject**](NextStepCardSubject.md) |  | [optional]
**at** | **\DateTime** |  | [optional]

[[Back to Model list]](../../README.md#models) [[Back to API list]](../../README.md#endpoints) [[Back to README]](../../README.md)
