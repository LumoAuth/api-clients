# GetNextStepsResponseData


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**main** | [**NextStepCard**](NextStepCard.md) |  | [optional] 
**others** | [**List[NextStepCard]**](NextStepCard.md) |  | [optional] 
**generated_at** | **datetime** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.get_next_steps_response_data import GetNextStepsResponseData

# TODO update the JSON string below
json = "{}"
# create an instance of GetNextStepsResponseData from a JSON string
get_next_steps_response_data_instance = GetNextStepsResponseData.from_json(json)
# print the JSON string representation of the object
print(GetNextStepsResponseData.to_json())

# convert the object into a dict
get_next_steps_response_data_dict = get_next_steps_response_data_instance.to_dict()
# create an instance of GetNextStepsResponseData from a dict
get_next_steps_response_data_from_dict = GetNextStepsResponseData.from_dict(get_next_steps_response_data_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


