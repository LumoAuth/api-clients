# UpdateUserRolesRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Roles** | **[]string** | The full list of role slugs. A slug that is no role of the organization refuses the request (400) and changes nothing. | 

## Methods

### NewUpdateUserRolesRequest

`func NewUpdateUserRolesRequest(roles []string, ) *UpdateUserRolesRequest`

NewUpdateUserRolesRequest instantiates a new UpdateUserRolesRequest object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewUpdateUserRolesRequestWithDefaults

`func NewUpdateUserRolesRequestWithDefaults() *UpdateUserRolesRequest`

NewUpdateUserRolesRequestWithDefaults instantiates a new UpdateUserRolesRequest object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetRoles

`func (o *UpdateUserRolesRequest) GetRoles() []string`

GetRoles returns the Roles field if non-nil, zero value otherwise.

### GetRolesOk

`func (o *UpdateUserRolesRequest) GetRolesOk() (*[]string, bool)`

GetRolesOk returns a tuple with the Roles field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRoles

`func (o *UpdateUserRolesRequest) SetRoles(v []string)`

SetRoles sets Roles field to given value.



[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


