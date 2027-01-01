# GetNextStepsResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | [**GetNextStepsResponseData**](GetNextStepsResponseData.md) |  | [optional] 

## Example

```python
from lumoauth_api_client.models.get_next_steps_response import GetNextStepsResponse

# TODO update the JSON string below
json = "{}"
# create an instance of GetNextStepsResponse from a JSON string
get_next_steps_response_instance = GetNextStepsResponse.from_json(json)
# print the JSON string representation of the object
print(GetNextStepsResponse.to_json())

# convert the object into a dict
get_next_steps_response_dict = get_next_steps_response_instance.to_dict()
# create an instance of GetNextStepsResponse from a dict
get_next_steps_response_from_dict = GetNextStepsResponse.from_dict(get_next_steps_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


