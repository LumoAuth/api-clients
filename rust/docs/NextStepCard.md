# NextStepCard

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**key** | **String** | Stable name of the card. Use it to tell cards apart between calls. | 
**kind** | **String** |  | 
**title** | **String** |  | 
**body** | **String** |  | 
**cause** | Option<**String**> | Why LumoAuth refused the request. | [optional]
**fix** | Option<**String**> | What to change. | [optional]
**facts** | [**Vec<models::NextStepCardFactsInner>**](NextStepCard_facts_inner.md) |  | 
**action** | Option<[**models::NextStepCardAction**](NextStepCard_action.md)> |  | [optional]
**secondary_action** | Option<[**models::NextStepCardSecondaryAction**](NextStepCard_secondaryAction.md)> |  | [optional]
**docs_url** | Option<**String**> |  | [optional]
**subject** | Option<[**models::NextStepCardSubject**](NextStepCard_subject.md)> |  | [optional]
**at** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


