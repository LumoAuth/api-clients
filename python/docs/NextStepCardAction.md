# NextStepCardAction


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**label** | **str** |  | [optional] 
**url** | **str** | The portal page where the step is done. | [optional] 

## Example

```python
from lumoauth_api_client.models.next_step_card_action import NextStepCardAction

# TODO update the JSON string below
json = "{}"
# create an instance of NextStepCardAction from a JSON string
next_step_card_action_instance = NextStepCardAction.from_json(json)
# print the JSON string representation of the object
print(NextStepCardAction.to_json())

# convert the object into a dict
next_step_card_action_dict = next_step_card_action_instance.to_dict()
# create an instance of NextStepCardAction from a dict
next_step_card_action_from_dict = NextStepCardAction.from_dict(next_step_card_action_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


