# IntrospectResponseSubjectOrigin

Only for a token that an agent holds for a user from your identity provider: the outside issuer and the subject as that issuer signed them.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**iss** | **str** |  | [optional] 
**sub** | **str** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.introspect_response_subject_origin import IntrospectResponseSubjectOrigin

# TODO update the JSON string below
json = "{}"
# create an instance of IntrospectResponseSubjectOrigin from a JSON string
introspect_response_subject_origin_instance = IntrospectResponseSubjectOrigin.from_json(json)
# print the JSON string representation of the object
print(IntrospectResponseSubjectOrigin.to_json())

# convert the object into a dict
introspect_response_subject_origin_dict = introspect_response_subject_origin_instance.to_dict()
# create an instance of IntrospectResponseSubjectOrigin from a dict
introspect_response_subject_origin_from_dict = IntrospectResponseSubjectOrigin.from_dict(introspect_response_subject_origin_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


