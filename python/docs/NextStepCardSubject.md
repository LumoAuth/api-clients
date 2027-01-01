# NextStepCardSubject


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**type** | **str** | What the card is about: &#x60;application&#x60;, &#x60;mcp_server&#x60;, &#x60;agent&#x60;, &#x60;tether_device&#x60;, &#x60;api_key&#x60; or &#x60;path&#x60;. | [optional] 
**id** | **str** |  | [optional] 
**name** | **str** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.next_step_card_subject import NextStepCardSubject

# TODO update the JSON string below
json = "{}"
# create an instance of NextStepCardSubject from a JSON string
next_step_card_subject_instance = NextStepCardSubject.from_json(json)
# print the JSON string representation of the object
print(NextStepCardSubject.to_json())

# convert the object into a dict
next_step_card_subject_dict = next_step_card_subject_instance.to_dict()
# create an instance of NextStepCardSubject from a dict
next_step_card_subject_from_dict = NextStepCardSubject.from_dict(next_step_card_subject_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


