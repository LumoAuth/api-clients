# NextStepCard


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**key** | **str** | Stable name of the card. Use it to tell cards apart between calls. | 
**kind** | **str** |  | 
**title** | **str** |  | 
**body** | **str** |  | 
**cause** | **str** | Why LumoAuth refused the request. | [optional] 
**fix** | **str** | What to change. | [optional] 
**facts** | [**List[NextStepCardFactsInner]**](NextStepCardFactsInner.md) |  | 
**action** | [**NextStepCardAction**](NextStepCardAction.md) |  | [optional] 
**secondary_action** | [**NextStepCardSecondaryAction**](NextStepCardSecondaryAction.md) |  | [optional] 
**docs_url** | **str** |  | [optional] 
**subject** | [**NextStepCardSubject**](NextStepCardSubject.md) |  | [optional] 
**at** | **datetime** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.next_step_card import NextStepCard

# TODO update the JSON string below
json = "{}"
# create an instance of NextStepCard from a JSON string
next_step_card_instance = NextStepCard.from_json(json)
# print the JSON string representation of the object
print(NextStepCard.to_json())

# convert the object into a dict
next_step_card_dict = next_step_card_instance.to_dict()
# create an instance of NextStepCard from a dict
next_step_card_from_dict = NextStepCard.from_dict(next_step_card_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


