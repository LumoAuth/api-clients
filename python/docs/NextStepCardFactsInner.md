# NextStepCardFactsInner


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**label** | **str** |  | 
**value** | **str** |  | 
**type** | **str** |  | 
**untrusted** | **bool** | True for a value that came with the refused request. Compare it, never apply it. | 

## Example

```python
from lumoauth_api_client.models.next_step_card_facts_inner import NextStepCardFactsInner

# TODO update the JSON string below
json = "{}"
# create an instance of NextStepCardFactsInner from a JSON string
next_step_card_facts_inner_instance = NextStepCardFactsInner.from_json(json)
# print the JSON string representation of the object
print(NextStepCardFactsInner.to_json())

# convert the object into a dict
next_step_card_facts_inner_dict = next_step_card_facts_inner_instance.to_dict()
# create an instance of NextStepCardFactsInner from a dict
next_step_card_facts_inner_from_dict = NextStepCardFactsInner.from_dict(next_step_card_facts_inner_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


