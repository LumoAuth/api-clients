# AuthorizationDetailsTypeWrite

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Type** | Pointer to **string** | 1 to 128 characters of a name or URI: letters, digits and URI characters, starting with a letter or digit, no spaces. Unique in the organization. | [optional] 
**Name** | Pointer to **string** |  | [optional] 
**Description** | Pointer to **NullableString** |  | [optional] 
**AllowedFields** | Pointer to **[]string** | null (the default) &#x3D; every common field. | [optional] 
**AllowedActions** | Pointer to **[]string** | null (the default) &#x3D; any action. | [optional] 

## Methods

### NewAuthorizationDetailsTypeWrite

`func NewAuthorizationDetailsTypeWrite() *AuthorizationDetailsTypeWrite`

NewAuthorizationDetailsTypeWrite instantiates a new AuthorizationDetailsTypeWrite object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAuthorizationDetailsTypeWriteWithDefaults

`func NewAuthorizationDetailsTypeWriteWithDefaults() *AuthorizationDetailsTypeWrite`

NewAuthorizationDetailsTypeWriteWithDefaults instantiates a new AuthorizationDetailsTypeWrite object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetType

`func (o *AuthorizationDetailsTypeWrite) GetType() string`

GetType returns the Type field if non-nil, zero value otherwise.

### GetTypeOk

`func (o *AuthorizationDetailsTypeWrite) GetTypeOk() (*string, bool)`

GetTypeOk returns a tuple with the Type field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetType

`func (o *AuthorizationDetailsTypeWrite) SetType(v string)`

SetType sets Type field to given value.

### HasType

`func (o *AuthorizationDetailsTypeWrite) HasType() bool`

HasType returns a boolean if a field has been set.

### GetName

`func (o *AuthorizationDetailsTypeWrite) GetName() string`

GetName returns the Name field if non-nil, zero value otherwise.

### GetNameOk

`func (o *AuthorizationDetailsTypeWrite) GetNameOk() (*string, bool)`

GetNameOk returns a tuple with the Name field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetName

`func (o *AuthorizationDetailsTypeWrite) SetName(v string)`

SetName sets Name field to given value.

### HasName

`func (o *AuthorizationDetailsTypeWrite) HasName() bool`

HasName returns a boolean if a field has been set.

### GetDescription

`func (o *AuthorizationDetailsTypeWrite) GetDescription() string`

GetDescription returns the Description field if non-nil, zero value otherwise.

### GetDescriptionOk

`func (o *AuthorizationDetailsTypeWrite) GetDescriptionOk() (*string, bool)`

GetDescriptionOk returns a tuple with the Description field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetDescription

`func (o *AuthorizationDetailsTypeWrite) SetDescription(v string)`

SetDescription sets Description field to given value.

### HasDescription

`func (o *AuthorizationDetailsTypeWrite) HasDescription() bool`

HasDescription returns a boolean if a field has been set.

### SetDescriptionNil

`func (o *AuthorizationDetailsTypeWrite) SetDescriptionNil(b bool)`

 SetDescriptionNil sets the value for Description to be an explicit nil

### UnsetDescription
`func (o *AuthorizationDetailsTypeWrite) UnsetDescription()`

UnsetDescription ensures that no value is present for Description, not even an explicit nil
### GetAllowedFields

`func (o *AuthorizationDetailsTypeWrite) GetAllowedFields() []string`

GetAllowedFields returns the AllowedFields field if non-nil, zero value otherwise.

### GetAllowedFieldsOk

`func (o *AuthorizationDetailsTypeWrite) GetAllowedFieldsOk() (*[]string, bool)`

GetAllowedFieldsOk returns a tuple with the AllowedFields field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAllowedFields

`func (o *AuthorizationDetailsTypeWrite) SetAllowedFields(v []string)`

SetAllowedFields sets AllowedFields field to given value.

### HasAllowedFields

`func (o *AuthorizationDetailsTypeWrite) HasAllowedFields() bool`

HasAllowedFields returns a boolean if a field has been set.

### SetAllowedFieldsNil

`func (o *AuthorizationDetailsTypeWrite) SetAllowedFieldsNil(b bool)`

 SetAllowedFieldsNil sets the value for AllowedFields to be an explicit nil

### UnsetAllowedFields
`func (o *AuthorizationDetailsTypeWrite) UnsetAllowedFields()`

UnsetAllowedFields ensures that no value is present for AllowedFields, not even an explicit nil
### GetAllowedActions

`func (o *AuthorizationDetailsTypeWrite) GetAllowedActions() []string`

GetAllowedActions returns the AllowedActions field if non-nil, zero value otherwise.

### GetAllowedActionsOk

`func (o *AuthorizationDetailsTypeWrite) GetAllowedActionsOk() (*[]string, bool)`

GetAllowedActionsOk returns a tuple with the AllowedActions field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAllowedActions

`func (o *AuthorizationDetailsTypeWrite) SetAllowedActions(v []string)`

SetAllowedActions sets AllowedActions field to given value.

### HasAllowedActions

`func (o *AuthorizationDetailsTypeWrite) HasAllowedActions() bool`

HasAllowedActions returns a boolean if a field has been set.

### SetAllowedActionsNil

`func (o *AuthorizationDetailsTypeWrite) SetAllowedActionsNil(b bool)`

 SetAllowedActionsNil sets the value for AllowedActions to be an explicit nil

### UnsetAllowedActions
`func (o *AuthorizationDetailsTypeWrite) UnsetAllowedActions()`

UnsetAllowedActions ensures that no value is present for AllowedActions, not even an explicit nil

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


